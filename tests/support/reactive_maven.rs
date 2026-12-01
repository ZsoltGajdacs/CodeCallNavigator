use codecallnavigator_core::model::GraphData;
use std::path::Path;

pub fn assert_generated_declarations(graph: &GraphData, root: &Path) {
    for (module, mapper) in [
        (
            "stock-service",
            "fixture.inventory.service.StockWriteMapperImpl",
        ),
        (
            "stock-report",
            "fixture.inventory.report.StockReportMapperImpl",
        ),
    ] {
        for (container, generated_root) in [
            (
                "fixture.inventory.generated.StockKey",
                "stock-schema/src/main/java",
            ),
            (
                "fixture.inventory.generated.StockRow",
                "stock-schema/src/main/java",
            ),
            (mapper, "annotations"),
        ] {
            let owner = format!(":{module}");
            let source_root = root
                .join(module)
                .join("target/generated-sources")
                .join(generated_root);
            let expected_file = source_root
                .join(container.replace('.', "/"))
                .with_extension("java");
            let mut declarations = graph
                .nodes
                .iter()
                .filter(|node| {
                    node.container == container && node.project.ends_with(&owner) && !node.is_test
                })
                .peekable();
            assert!(
                declarations.peek().is_some(),
                "Missing {container} in {module}"
            );
            for node in declarations {
                assert!(
                    node.is_generated,
                    "Expected a generated declaration: {}",
                    node.signature
                );
                assert_eq!(
                    Path::new(&node.file),
                    expected_file,
                    "Wrong Java source owner for {}",
                    node.signature
                );
            }
            assert!(
                expected_file.is_file(),
                "Missing generated source {expected_file:?}"
            );
        }
    }
}
