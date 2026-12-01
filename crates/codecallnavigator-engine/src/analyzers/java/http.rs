//! Bind compiler-qualified HTTP declarations to methods in their owning source context.
use super::{
    flow_inventory::BindingContext, normalize::identity_prefix, source_inventory::Inventories,
};
use crate::model::{GraphData, SourceSite};
use anyhow::Result;
use codecallnavigator_core::boundary::{BoundaryInventory, RouteFact};
use serde::Deserialize;
use std::collections::HashSet;

#[derive(Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Framework {
    Spring,
    JaxRs,
}

impl Framework {
    fn name(self) -> &'static str {
        match self {
            Self::Spring => "spring",
            Self::JaxRs => "jax_rs",
        }
    }

    fn diagnostic(self) -> &'static str {
        match self {
            Self::Spring => {
                "Spring HTTP routes describe compiler-qualified controller mappings; deployment context paths, global MVC prefixes, bean registration and custom runtime routing are not proven. Unsupported constraints and inherited/composed mappings remain ambiguity blockers."
            }
            Self::JaxRs => {
                "JAX-RS HTTP routes describe declared resource paths. Runtime registration and deployment prefixes are outside static discovery."
            }
        }
    }
}

#[derive(Deserialize)]
pub(super) struct SourceRoute {
    framework: Framework,
    symbol: Option<String>,
    path: Option<String>,
    methods: Vec<String>,
    site: SourceSite,
    restrictions: Vec<String>,
}

struct Owner<'a> {
    build: &'a str,
    application: &'a str,
    prefix: &'a str,
}

impl SourceRoute {
    pub(super) fn read(encoded: &str, requires_framework_name: bool) -> Result<Self> {
        if requires_framework_name {
            return Ok(serde_json::from_str(encoded)?);
        }
        // Legacy inventories had exactly one HTTP framework and omitted its name.
        let mut value: serde_json::Map<String, serde_json::Value> = serde_json::from_str(encoded)?;
        value.insert("framework".into(), Framework::Spring.name().into());
        Ok(serde_json::from_value(serde_json::Value::Object(value))?)
    }

    fn bind(&self, owner: &Owner<'_>, symbols: &HashSet<&str>) -> RouteFact {
        let framework = self.framework.name();
        let mut restrictions = self.restrictions.clone();
        let symbol = self
            .symbol
            .as_ref()
            .map(|key| format!("{}{key}", owner.prefix))
            .filter(|id| symbols.contains(id.as_str()));
        if symbol.is_none() {
            restrictions.push(format!("{framework}.handler_identity_unavailable"));
        }
        RouteFact {
            symbol,
            build: owner.build.into(),
            application: owner.application.into(),
            framework: framework.into(),
            kind: "http".into(),
            path: self.path.clone(),
            methods: self.methods.clone(),
            site: self.site.clone(),
            restrictions,
            order: (self.framework == Framework::Spring).then_some(0),
        }
    }
}

pub(super) fn attach(
    context: BindingContext<'_>,
    inventories: &Inventories,
    graph: &mut GraphData,
) -> Result<()> {
    let symbols = graph.nodes.iter().map(|node| node.id.as_str()).collect();
    let mut routes = Vec::new();
    let build = context.build.path.to_string_lossy();
    for (&input, inventory) in inventories {
        let Some(source) = context.inputs[input - 1].source_set.as_ref() else {
            continue;
        };
        let prefix = identity_prefix(context.build, source);
        if context.owner.is_some_and(|owner| owner != prefix) {
            continue;
        }
        let owner = Owner {
            build: &build,
            application: source.application.as_deref().unwrap_or(&source.project),
            prefix: &prefix,
        };
        routes.extend(
            inventory
                .http_routes
                .iter()
                .map(|route| route.bind(&owner, &symbols)),
        );
        graph
            .diagnostics
            .extend(inventory.http_diagnostics.iter().cloned());
    }
    publish(routes, graph)
}

fn publish(routes: Vec<RouteFact>, graph: &mut GraphData) -> Result<()> {
    if !routes.is_empty() {
        for framework in [Framework::Spring, Framework::JaxRs] {
            if routes
                .iter()
                .any(|route| route.framework == framework.name())
            {
                graph.diagnostics.push(framework.diagnostic().into());
            }
        }
        let entries = graph.entry_points.get_or_insert_with(Default::default);
        entries
            .framework_entries
            .extend(routes.iter().filter_map(|route| route.symbol.clone()));
        entries.framework_entries.sort();
        entries.framework_entries.dedup();
        codecallnavigator_core::boundary::merge(
            &mut graph.boundaries,
            Some(BoundaryInventory {
                version: 1,
                routes,
                uses: Vec::new(),
            }),
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn binds_only_symbols_owned_by_the_route_source_set() {
        let route = SourceRoute::read(
            r#"{"framework":"jax_rs","symbol":"Resource:handle()|void","path":"/items","methods":["M-SEARCH"],"site":{"file":"Resource.java","line":1},"restrictions":[]}"#,
            true,
        )
        .unwrap();
        let owner = Owner {
            build: "pom.xml",
            application: "implementation",
            prefix: "implementation|",
        };
        let api_symbol = "api|Resource:handle()|void";
        let implementation_symbol = "implementation|Resource:handle()|void";

        let fact = route.bind(&owner, &HashSet::from([api_symbol, implementation_symbol]));
        assert_eq!(fact.symbol.as_deref(), Some(implementation_symbol));
        assert_eq!(fact.application, owner.application);
        assert_eq!(fact.methods, ["M-SEARCH"]);
        assert!(fact.restrictions.is_empty());
        assert_eq!(fact.order, None);

        let missing = route.bind(&owner, &HashSet::from([api_symbol]));
        assert_eq!(missing.symbol, None);
        assert_eq!(
            missing.restrictions,
            ["jax_rs.handler_identity_unavailable"]
        );
    }
}
