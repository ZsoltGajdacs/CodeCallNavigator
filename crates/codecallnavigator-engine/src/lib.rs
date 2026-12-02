//! Compiler-backed language adapters and shared analysis orchestration.
pub use codecallnavigator_core::{
    architecture, discovery, fingerprint, flow, graph, graphviz, method_policy, metrics, model,
    store,
};
pub mod analyzers;
pub mod failure;
pub mod process_ownership;

/// Version embedded by the packager, or the Cargo package version for local builds.
pub const VERSION: &str = match option_env!("CODECALLNAVIGATOR_RELEASE_VERSION") {
    Some(version) => version,
    None => env!("CARGO_PKG_VERSION"),
};

/// Development resource root; packaged runs discover adjacent Resources first.
pub fn repository_root() -> std::path::PathBuf {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    root.canonicalize().unwrap_or(root)
}
