//! Project-relative presentation for native TypeScript diagnostic samples.
use codecallnavigator::protocol::{CompilerDiagnostic, DiagnosticGroup, TypeScriptDiagnostics};
use std::path::Path;

pub(super) fn summary(diagnostics: &TypeScriptDiagnostics) -> String {
    let counts = &diagnostics.counts;
    format!(
        "TypeScript {} · {} project · {} dependency · {} without a file",
        diagnostics.compiler_version, counts.project, counts.dependency, counts.unlocated
    )
}

pub(super) fn examples(diagnostics: &TypeScriptDiagnostics, project: Option<&Path>) -> Vec<String> {
    [
        DiagnosticGroup::Project,
        DiagnosticGroup::Dependency,
        DiagnosticGroup::Unlocated,
    ]
    .into_iter()
    .flat_map(|group| {
        diagnostics
            .examples
            .iter()
            .filter(move |item| item.group == group)
    })
    .map(|item| example(item, project))
    .collect()
}

fn example(item: &CompilerDiagnostic, project: Option<&Path>) -> String {
    let code = format!("TS{}", item.code);
    let Some(path) = item.path.as_deref() else {
        return format!("{code} · {}", item.message);
    };
    let path = super::relative_path(path, project).display();
    let location = match (item.line, item.column) {
        (Some(line), Some(column)) => format!("{path}:{line}:{column}"),
        _ => path.to_string(),
    };
    format!("{location} · {code} · {}", item.message)
}
