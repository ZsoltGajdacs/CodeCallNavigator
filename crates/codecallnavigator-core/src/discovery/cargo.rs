use super::BuildTarget;
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};

/// Explicit Cargo configuration shared by direct analysis and saved selections.
#[derive(Clone, Debug, Default, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct CargoOptions {
    pub features: Vec<String>,
    pub no_default_features: bool,
    pub target_triple: Option<String>,
}

impl CargoOptions {
    pub fn normalize(&mut self) -> Result<()> {
        for feature in &self.features {
            ensure!(
                valid_feature(feature),
                "Expected one Cargo feature name, found {feature:?}"
            );
        }
        if let Some(triple) = &self.target_triple {
            ensure!(
                valid_target_triple(triple),
                "Invalid Cargo target triple: {triple:?}"
            );
        }
        self.features.sort();
        self.features.dedup();
        Ok(())
    }
}

fn valid_feature(feature: &str) -> bool {
    !feature.is_empty()
        && !feature.starts_with('-')
        && !feature
            .chars()
            .any(|c| c.is_control() || c.is_whitespace() || c == ',')
}

fn valid_target_triple(triple: &str) -> bool {
    !triple.is_empty()
        && !triple.starts_with(['-', '.'])
        && !triple.ends_with('.')
        && !triple.ends_with(".json")
        && triple
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_' | b'.'))
}

/// Apply invocation-wide settings, or validate saved per-target settings.
pub fn configure_cargo(targets: &mut [BuildTarget], requested: Option<CargoOptions>) -> Result<()> {
    ensure!(
        requested.is_none() || targets.iter().any(BuildTarget::is_cargo),
        "Cargo options require at least one selected Cargo build"
    );
    let normalized = targets
        .iter()
        .map(|target| target_options(target, requested.as_ref()))
        .collect::<Result<Vec<_>>>()?;
    for (target, options) in targets.iter_mut().zip(normalized) {
        target.cargo = options;
    }
    Ok(())
}

fn target_options(
    target: &BuildTarget,
    requested: Option<&CargoOptions>,
) -> Result<Option<CargoOptions>> {
    if !target.is_cargo() {
        ensure!(
            target.cargo.is_none(),
            "Cargo options require a Cargo build"
        );
        return Ok(None);
    }
    let Some(mut options) = requested.or(target.cargo.as_ref()).cloned() else {
        return Ok(None);
    };
    options.normalize()?;
    Ok((options != CargoOptions::default()).then_some(options))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn target(language: &str, kind: &str) -> BuildTarget {
        BuildTarget {
            path: "manifest".into(),
            language: language.into(),
            kind: kind.into(),
            label: String::new(),
            cargo: None,
        }
    }

    #[test]
    fn normalizes_invocation_options_for_cargo_targets_only() {
        let mut builds = [target("rust", "cargo"), target("java", "maven")];
        let options = CargoOptions {
            features: vec!["one/z".into(), "a".into(), "a".into()],
            no_default_features: true,
            target_triple: Some("aarch64-apple-darwin".into()),
        };
        configure_cargo(&mut builds, Some(options)).unwrap();
        assert_eq!(builds[0].cargo.as_ref().unwrap().features, ["a", "one/z"]);
        assert_eq!(builds[1].cargo, None);
    }

    #[test]
    fn rejects_options_without_cargo_and_invalid_target_triples() {
        assert!(
            configure_cargo(
                &mut [target("java", "maven")],
                Some(CargoOptions::default()),
            )
            .is_err()
        );
        let mut invalid = CargoOptions {
            target_triple: Some("targets/custom.json".into()),
            ..CargoOptions::default()
        };
        assert!(invalid.normalize().is_err());
        invalid.target_triple = Some("thumbv8m.main-none-eabi".into());
        assert!(invalid.normalize().is_ok());
    }
}
