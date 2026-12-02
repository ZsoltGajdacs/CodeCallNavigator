use anyhow::{Result, bail, ensure};
use std::path::PathBuf;

pub fn engine_path(mut arguments: impl Iterator<Item = String>) -> Result<PathBuf> {
    match (
        arguments.next().as_deref(),
        arguments.next(),
        arguments.next(),
    ) {
        (Some("--engine"), Some(path), None) => {
            ensure!(
                !path.trim().is_empty(),
                "--engine requires a nonempty value"
            );
            Ok(path.into())
        }
        _ => bail!("Expected --engine CLI. Supply a project in each MCP tool call"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_engine_without_startup_project() {
        let engine = engine_path(["--engine", "/missing/cli"].map(str::to_owned).into_iter());
        assert_eq!(engine.unwrap(), PathBuf::from("/missing/cli"));
    }

    #[test]
    fn rejects_invalid_and_project_bound_startup_configuration() {
        for args in [
            vec![],
            vec!["--engine"],
            vec!["--engine", ""],
            vec!["--engine", "cli", "--project", "/project"],
            vec!["--engine", "cli", "--root", "lib=/library"],
            vec!["--engine", "cli", "--engine", "other"],
        ] {
            assert!(engine_path(args.into_iter().map(str::to_owned)).is_err());
        }
    }
}
