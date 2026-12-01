//! Real MSBuild restore/import provenance, including timestamp-only rewrites.
use codecallnavigator_core::artifact;
use serde_json::{Value, json};
use std::{
    fs,
    path::Path,
    process::{Command, Stdio},
};

const PROJECT: &str = "<Project Sdk=\"Microsoft.NET.Sdk\"><PropertyGroup><TargetFramework>net11.0</TargetFramework></PropertyGroup></Project>";

fn command(root: &Path, operation: &str, imports: Option<&Path>) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_codecallnavigator-engine"));
    command.args([operation, "--project"]).arg(root);
    if let Some(imports) = imports {
        command
            .arg("--root")
            .arg(format!("imports={}", imports.display()));
    }
    command
}

fn analyze(root: &Path) -> Value {
    analyze_with_imports(root, None)
}

fn analyze_with_imports(root: &Path, imports: Option<&Path>) -> Value {
    analyze_target(root, "Fixture.csproj", imports)
}

fn analyze_target(root: &Path, target: &str, imports: Option<&Path>) -> Value {
    let output = command(root, "analyze", imports)
        .arg(target)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::to_value(artifact::load(root).unwrap()).unwrap()
}

fn project(root: &Path) {
    fs::create_dir_all(root).unwrap();
    fs::write(root.join("Fixture.csproj"), PROJECT).unwrap();
    fs::write(
        root.join("App.cs"),
        "public class App { public static int Leaf() => 1; public static int Start() => Leaf(); }",
    )
    .unwrap();
}

fn checked(command: &mut Command) -> Vec<u8> {
    let output = command.output().unwrap();
    assert!(
        output.status.success(),
        "{command:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    output.stdout
}

fn git(root: &Path, args: &[&str]) -> Vec<u8> {
    checked(
        Command::new("git")
            .args([
                "-c",
                "user.email=fixture@example.invalid",
                "-c",
                "user.name=Fixture",
            ])
            .arg("-C")
            .arg(root)
            .args(args),
    )
}

fn referenced_assembly(root: &Path) -> std::path::PathBuf {
    project(root);
    checked(
        Command::new("dotnet")
            .current_dir(root)
            .env("DOTNET_CLI_USE_MSBUILD_SERVER", "0")
            .env("MSBUILDDISABLENODEREUSE", "1")
            .args(["build", "Fixture.csproj", "--nologo", "-o", "published"]),
    );
    root.join("published/Fixture.dll")
}

fn assert_retained_snapshot(root: &Path, cache: &Path) {
    let commit = String::from_utf8(git(root, &["rev-parse", "HEAD"])).unwrap();
    let retained: Value = serde_json::from_slice(&checked(
        command(root, "prepare-snapshot", None)
            .env("CODECALLNAVIGATOR_GRAPH_LIBRARY", cache)
            .args(["--revision", "HEAD", "--target", "Fixture.csproj"]),
    ))
    .unwrap();
    let status: Value = serde_json::from_slice(&checked(
        command(root, "snapshot-status", None)
            .env("CODECALLNAVIGATOR_GRAPH_LIBRARY", cache)
            .args(["--revision", "HEAD"]),
    ))
    .unwrap();
    assert_eq!(retained["identity"]["commit"], commit.trim());
    assert_eq!(status["snapshots"], serde_json::json!([retained]));
}

#[test]
#[ignore = "requires pinned CallAtlas and installed .NET 11 SDK"]
fn snapshots_use_compiler_references_and_ignore_incidental_artifacts() {
    let temporary = tempfile::tempdir().unwrap();
    let base = temporary.path().canonicalize().unwrap();
    let assembly = referenced_assembly(&base.join("library"));
    let root = base.join("app");
    project(&root);
    fs::create_dir(root.join("custom-reference")).unwrap();
    let library = root.join("custom-reference/Fixture.dll");
    fs::copy(assembly, &library).unwrap();
    let build = PROJECT.replace(
        "</Project>",
        r#"<PropertyGroup><AssemblyName>Consumer</AssemblyName></PropertyGroup>
        <ItemGroup><Reference Include="Fixture"><HintPath>custom-reference/Fixture.dll</HintPath></Reference></ItemGroup>
        <Target Name="IncidentalOutput" BeforeTargets="CoreCompile">
          <MakeDir Directories="$(MSBuildProjectDirectory)/unrelated-output" />
        </Target></Project>"#,
    );
    fs::write(root.join("Fixture.csproj"), build).unwrap();
    fs::write(
        root.join("App.cs"),
        "public class Consumer { public static int Call() => App.Leaf(); }",
    )
    .unwrap();
    fs::write(
        root.join(".gitignore"),
        "/obj/\n/bin/\n/unrelated-output/\n",
    )
    .unwrap();
    git(&root, &["init", "--quiet"]);
    git(&root, &["add", "."]);
    git(
        &root,
        &["commit", "--quiet", "-m", "C# compiler evidence fixture"],
    );

    assert_retained_snapshot(&root, &base.join("snapshot-library"));
    let artifact = analyze(&root);
    assert!(
        root.join("unrelated-output").is_dir(),
        "The real build did not create the incidental output"
    );
    assert!(
        input_paths(&artifact)
            .iter()
            .any(|path| path == "@repo/custom-reference/Fixture.dll"),
        "The resolved Roslyn reference is missing from saved inputs"
    );
    fs::write(library, "reference contents changed").unwrap();
    let verified = command(&root, "verify", None).output().unwrap();
    let report: Value = serde_json::from_slice(&verified.stdout).unwrap();
    assert_eq!(report["input_status"], "stale");
    assert!(
        report["reasons"]
            .as_array()
            .unwrap()
            .iter()
            .any(|reason| reason["path"] == "@repo/custom-reference/Fixture.dll")
    );
}

fn input_paths(artifact: &Value) -> Vec<String> {
    artifact["graph"]["analysis"]["inputs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|input| input["path"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
#[ignore = "requires pinned CallAtlas and installed .NET 11 SDK"]
fn cold_and_warm_import_coverage_survives_identical_project_rewrites() {
    let temporary = tempfile::tempdir().unwrap();
    let root = temporary.path().canonicalize().unwrap();
    layered_project(&root);
    let cold = analyze(&root);
    let generated = "@repo/obj/Fixture.csproj.nuget.g.targets";
    assert!(input_paths(&cold).iter().any(|path| path == generated));
    fs::write(root.join("Fixture.csproj"), PROJECT).unwrap();
    let warm = analyze(&root);
    assert!(
        input_paths(&warm).iter().any(|path| path == generated),
        "Generated import disappeared after identical project rewrite: {:?}",
        input_paths(&warm)
    );
    assert_eq!(cold, warm, "Canonical content must ignore input mtimes");
    assert_saved_csharp_method_dependency(&warm);
    assert_saved_layered_architecture(&root);
    retain_evidence(&cold, &warm);
    let independent = tempfile::tempdir().unwrap();
    layered_project(independent.path());
    assert_eq!(
        warm,
        analyze(independent.path()),
        "Independent clean input coverage must match"
    );
}

fn assert_saved_csharp_method_dependency(artifact: &Value) {
    let facts: codecallnavigator_core::architecture::ArchitectureFacts =
        serde_json::from_value(artifact["graph"]["architecture"].clone()).unwrap();
    let service = facts
        .files
        .iter()
        .flat_map(|file| &file.type_declarations)
        .find(|declaration| declaration.name.ends_with("Services.LookupService"))
        .unwrap();
    let load = service
        .methods
        .iter()
        .find(|method| method.name == "Load")
        .unwrap();
    assert!(
        load.called_types
            .iter()
            .any(|target| target.ends_with("Persistence.LookupRepository"))
    );
    assert!(!load.called_symbols.is_empty());
}

fn layered_project(root: &Path) {
    project(root);
    fs::write(
        root.join("App.cs"),
        r#"
namespace Web {
    public static class OrderController { public static int Read() => Services.LookupService.Load(); }
    public static class CustomerController { public static int Read() => Services.LookupService.Load(); }
}
namespace Services {
    public static class LookupService { public static int Load() => Persistence.LookupRepository.Find(); }
}
namespace Persistence {
    public static class LookupRepository { public static int Find() => 1; }
}
"#,
    )
    .unwrap();
}

fn assert_saved_layered_architecture(root: &Path) {
    let status = saved_query(root, &Value::Null, json!({"kind":"status"}));
    let response = saved_query(
        root,
        &status["generation"],
        json!({"kind":"architecture_boundaries","selection":{"kind":"overview"}}),
    );
    let report = &response["result"];
    assert_eq!(report["selected"], "layered", "{report}");
    let layered = report["candidates"]
        .as_array()
        .unwrap()
        .iter()
        .find(|candidate| candidate["style"] == "layered")
        .unwrap();
    assert_eq!(
        layered["auto_assessment"]["signature_complete"], true,
        "{layered}"
    );
    assert_eq!(layered["auto_assessment"]["total_entries"], 0, "{layered}");
}

fn saved_query(root: &Path, generation: &Value, query: Value) -> Value {
    let mut child = Command::new(env!("CARGO_BIN_EXE_codecallnavigator-engine"))
        .arg("query")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let request =
        json!({"version":2,"project":root,"expected_generation":generation,"query":query});
    serde_json::to_writer(child.stdin.take().unwrap(), &request).unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

fn retain_evidence(cold: &Value, warm: &Value) {
    if let Some(path) = std::env::var_os("CODECALLNAVIGATOR_CSHARP_INPUT_EVIDENCE") {
        let record = serde_json::json!({"cold_inputs": cold["graph"]["analysis"]["inputs"], "warm_inputs": warm["graph"]["analysis"]["inputs"], "engine_versions": warm["graph"]["analysis"]["engine_versions"], "limitations": warm["graph"]["analysis"]["limitations"], "full_artifact_equal": cold == warm});
        fs::write(path, serde_json::to_vec_pretty(&record).unwrap()).unwrap();
    }
}

fn xml(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('"', "&quot;")
}

fn imported_project(base: &Path) -> (std::path::PathBuf, std::path::PathBuf) {
    let root = base.join("app--&");
    let imports = base.join("external--&");
    project(&root);
    fs::create_dir(&imports).unwrap();
    fs::write(base.join("Noise.props"), "<Project />").unwrap();
    fs::write(imports.join("Never.props"), "<Project />").unwrap();
    fs::write(imports.join("Inner--&.props"), "<Project><PropertyGroup><DefineConstants>$(DefineConstants);IMPORTED</DefineConstants></PropertyGroup></Project>").unwrap();
    fs::write(imports.join("Outer--&.props"), format!("<Project><!-- {} --><Import Project=\"$(MSBuildThisFileDirectory)Inner--&amp;.props\"/><Import Project=\"Never.props\" Condition=\"false\"/></Project>", base.join("Noise.props").display())).unwrap();
    let contents = PROJECT.replace(
        "</Project>",
        &format!(
            "<Import Project=\"{}\"/></Project>",
            xml("../external--&/Outer--&.props")
        ),
    );
    fs::write(root.join("Fixture.csproj"), contents).unwrap();
    fs::write(root.join("App.cs"), "public class App { public static int Start() => ImportedLeaf();\n#if IMPORTED\n public static int ImportedLeaf() => 1;\n#endif\n}").unwrap();
    (root, imports)
}

#[test]
#[ignore = "requires pinned CallAtlas and installed .NET 11 SDK"]
fn nested_external_property_imports_are_observed_and_failed_refresh_retains_artifact() {
    let base = tempfile::tempdir().unwrap();
    let (root, imports) = imported_project(base.path());
    let artifact = analyze_with_imports(&root, Some(&imports));
    let paths = input_paths(&artifact);
    assert!(paths.iter().any(|path| path == "@imports/Outer--&.props"));
    assert!(paths.iter().any(|path| path == "@imports/Inner--&.props"));
    assert!(
        !paths
            .iter()
            .any(|path| path.contains("Never.props") || path.contains("Noise.props"))
    );
    assert!(
        artifact["graph"]["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|node| node["label"] == "ImportedLeaf")
    );
    fs::write(imports.join("Inner--&.props"), "<Project><PropertyGroup><DefineConstants>$(DefineConstants);IMPORTED;CHANGED</DefineConstants></PropertyGroup></Project>").unwrap();
    let verified = command(&root, "verify", Some(&imports)).output().unwrap();
    let report: Value = serde_json::from_slice(&verified.stdout).unwrap();
    assert_eq!(report["input_status"], "stale");
    assert!(
        report["reasons"]
            .as_array()
            .unwrap()
            .iter()
            .any(|reason| reason["path"] == "@imports/Inner--&.props")
    );
    let saved =
        fs::read(codecallnavigator_core::artifact::working_manifest_path(&root).unwrap()).unwrap();
    fs::write(imports.join("Inner--&.props"), "<Project>").unwrap();
    let failed = command(&root, "analyze", Some(&imports))
        .arg("Fixture.csproj")
        .output()
        .unwrap();
    assert!(!failed.status.success());
    assert_eq!(
        fs::read(codecallnavigator_core::artifact::working_manifest_path(&root).unwrap()).unwrap(),
        saved
    );
}

#[test]
#[ignore = "requires pinned CallAtlas and installed .NET 11 SDK"]
fn empty_external_referenced_project_scope_detects_new_sources_after_publication() {
    let base = tempfile::tempdir().unwrap();
    let root = base.path().join("app");
    let empty = base.path().join("empty");
    project(&root);
    fs::create_dir(&empty).unwrap();
    fs::write(empty.join("Empty.csproj"), PROJECT).unwrap();
    fs::write(root.join("Fixture.csproj"), PROJECT.replace("</Project>", "<ItemGroup><ProjectReference Include=\"../empty/Empty.csproj\" /></ItemGroup></Project>")).unwrap();
    let artifact = analyze_with_imports(&root, Some(&empty));
    assert!(
        input_paths(&artifact)
            .iter()
            .any(|path| path == "@imports/")
    );
    fs::write(
        empty.join("New.cs"),
        "public class New { public static int Leaf() => 2; }",
    )
    .unwrap();
    let output = command(&root, "verify", Some(&empty)).output().unwrap();
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["input_status"], "stale");
    assert!(
        report["reasons"]
            .as_array()
            .unwrap()
            .iter()
            .any(|reason| reason["path"] == "@imports/")
    );
}

#[test]
#[ignore = "requires pinned CallAtlas and installed .NET 11 SDK"]
fn design_time_imports_and_external_source_globs_are_observed() {
    let base = tempfile::tempdir().unwrap();
    let root = base.path().join("app");
    let external = base.path().join("external");
    project(&root);
    fs::create_dir_all(external.join("linked")).unwrap();
    fs::write(
        external.join("linked/Linked.cs"),
        "public class Linked { public static int DesignLinked() => 3; }",
    )
    .unwrap();
    fs::write(external.join("Design.props"), "<Project><PropertyGroup><DefineConstants>$(DefineConstants);DESIGN_ONLY</DefineConstants></PropertyGroup><ItemGroup><Compile Include=\"$(MSBuildThisFileDirectory)linked/**/*.cs\" /></ItemGroup></Project>").unwrap();
    fs::write(root.join("Fixture.csproj"), PROJECT.replace("</Project>", "<Import Project=\"../external/Design.props\" Condition=\"'$(DesignTimeBuild)' == 'true'\" /></Project>")).unwrap();
    fs::write(root.join("App.cs"), "public class App {\n#if DESIGN_ONLY\npublic static int DesignOnly() => Linked.DesignLinked();\n#endif\n}").unwrap();
    let artifact = analyze_with_imports(&root, Some(&external));
    let nodes = artifact["graph"]["nodes"].as_array().unwrap();
    assert!(
        nodes.iter().any(|node| node["label"] == "DesignOnly"),
        "Real Roslyn must consume the design-time import"
    );
    let paths = input_paths(&artifact);
    assert!(
        paths.iter().any(|path| path == "@imports/Design.props"),
        "Consumed design import missing from inputs: {paths:?}"
    );
    assert!(
        paths
            .iter()
            .any(|path| path.trim_end_matches('/') == "@imports/linked"),
        "Design-only source scope missing: {paths:?}"
    );
    fs::write(
        external.join("linked/New.cs"),
        "public class New { public static int Added() => 4; }",
    )
    .unwrap();
    let output = command(&root, "verify", Some(&external)).output().unwrap();
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["input_status"], "stale");
}

#[test]
#[ignore = "requires pinned CallAtlas, .NET 11 SDK and cached .NET 10 targeting pack"]
fn every_roslyn_target_framework_import_is_observed() {
    let base = tempfile::tempdir().unwrap();
    let root = base.path().join("app");
    let external = base.path().join("external");
    project(&root);
    fs::create_dir(&external).unwrap();
    fs::write(external.join("Ten.props"), "<Project><PropertyGroup><DefineConstants>$(DefineConstants);FRAMEWORK_TEN</DefineConstants></PropertyGroup></Project>").unwrap();
    fs::write(external.join("Eleven.props"), "<Project><PropertyGroup><DefineConstants>$(DefineConstants);FRAMEWORK_ELEVEN</DefineConstants></PropertyGroup></Project>").unwrap();
    fs::write(root.join("Fixture.csproj"), "<Project Sdk=\"Microsoft.NET.Sdk\"><PropertyGroup><TargetFrameworks>net10.0;net11.0</TargetFrameworks></PropertyGroup><ItemGroup><KnownFrameworkReference Update=\"Microsoft.NETCore.App\" Condition=\"'$(TargetFramework)' == 'net10.0'\" TargetingPackVersion=\"10.0.9\" /></ItemGroup><Import Project=\"../external/Ten.props\" Condition=\"'$(TargetFramework)' == 'net10.0'\" /><Import Project=\"../external/Eleven.props\" Condition=\"'$(TargetFramework)' == 'net11.0'\" /></Project>").unwrap();
    fs::write(root.join("App.cs"), "public class App {\n#if FRAMEWORK_TEN\npublic static int Ten() => 10;\n#endif\n#if FRAMEWORK_ELEVEN\npublic static int Eleven() => 11;\n#endif\n}").unwrap();
    let artifact = analyze_with_imports(&root, Some(&external));
    let paths = input_paths(&artifact);
    assert!(
        paths.iter().any(|path| path == "@imports/Ten.props"),
        "First inner build import missing: {paths:?}"
    );
    assert!(
        paths.iter().any(|path| path == "@imports/Eleven.props"),
        "Second inner build import missing: {paths:?}"
    );
}

#[test]
#[ignore = "requires pinned CallAtlas and installed .NET 11 SDK"]
fn solution_directory_global_is_shared_with_roslyn_import_evaluation() {
    let base = tempfile::tempdir().unwrap();
    let (solution, external) = solution_project(base.path(), "solution");
    let artifact = analyze_target(&solution, "Fixture.slnx", Some(&external));
    assert!(
        artifact["graph"]["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|node| node["label"] == "FromSolution")
    );
    assert!(
        input_paths(&artifact)
            .iter()
            .any(|path| path == "@imports/Solution.props")
    );
}

#[test]
#[ignore = "requires pinned CallAtlas and installed .NET 11 SDK"]
fn normal_configured_ownership_is_preserved_while_design_dependencies_are_collected() {
    let base = tempfile::tempdir().unwrap();
    let root = base.path().join("app");
    let external = base.path().join("external");
    project(&root);
    fs::create_dir_all(external.join("linked")).unwrap();
    fs::write(
        external.join("linked/Design.cs"),
        "public class Design { public static int DesignFallback() => 2; }",
    )
    .unwrap();
    fs::write(external.join("Design.props"), "<Project><PropertyGroup><DefineConstants>$(DefineConstants);DESIGN_IMPORT</DefineConstants></PropertyGroup><ItemGroup><Compile Include=\"$(MSBuildThisFileDirectory)linked/**/*.cs\" /></ItemGroup></Project>").unwrap();
    fs::write(root.join("Fixture.csproj"), PROJECT.replace("</Project>", "<PropertyGroup><IsTestProject>false</IsTestProject><IsTestProject Condition=\"'$(DesignTimeBuild)' == 'true'\">true</IsTestProject></PropertyGroup><ItemGroup><Compile Update=\"App.cs\" AutoGen=\"false\" /><Compile Update=\"App.cs\" AutoGen=\"true\" Condition=\"'$(DesignTimeBuild)' == 'true'\" /></ItemGroup><Import Project=\"../external/Design.props\" Condition=\"'$(DesignTimeBuild)' == 'true'\" /></Project>")).unwrap();
    let artifact = analyze_with_imports(&root, Some(&external));
    let nodes = artifact["graph"]["nodes"].as_array().unwrap();
    let leaf = nodes.iter().find(|node| node["label"] == "Leaf").unwrap();
    assert_eq!(
        leaf["is_test"], false,
        "Design metadata overwrote configured normal ownership"
    );
    assert_eq!(
        leaf["is_generated"], false,
        "Design metadata overwrote configured normal generated classification"
    );
    assert!(nodes.iter().any(|node| node["label"] == "DesignFallback"));
    assert!(
        input_paths(&artifact)
            .iter()
            .any(|path| path == "@imports/Design.props")
    );
    assert!(
        input_paths(&artifact)
            .iter()
            .any(|path| path.trim_end_matches('/') == "@imports/linked")
    );
}

fn solution_project(base: &Path, name: &str) -> (std::path::PathBuf, std::path::PathBuf) {
    let solution = base.join(name);
    let root = solution.join("app");
    let external = base.join("shared");
    project(&root);
    fs::create_dir(&external).unwrap();
    fs::write(external.join("Solution.props"), "<Project><PropertyGroup><DefineConstants>$(DefineConstants);SOLUTION_IMPORT</DefineConstants></PropertyGroup></Project>").unwrap();
    fs::write(
        solution.join("Fixture.slnx"),
        "<Solution><Project Path=\"app/Fixture.csproj\" /></Solution>",
    )
    .unwrap();
    fs::write(root.join("Fixture.csproj"), PROJECT.replace("</Project>", "<Import Project=\"$(SolutionDir)../shared/Solution.props\" Condition=\"Exists('$(SolutionDir)../shared/Solution.props')\" /></Project>")).unwrap();
    fs::write(root.join("App.cs"), "public class App {\n#if SOLUTION_IMPORT\npublic static int FromSolution() => 1;\n#endif\n}").unwrap();
    (solution, external)
}

#[test]
#[ignore = "requires pinned CallAtlas and installed .NET 11 SDK"]
fn solution_paths_with_property_separators_and_percent_retain_real_compiler_imports() {
    let base = tempfile::tempdir().unwrap();
    let (solution, external) =
        solution_project(base.path(), "solution;DesignTimeBuild=FALSE,part%literal");
    // Test actual design-time consumption independently of Roslyn's upstream
    // raw SolutionDir interpolation behavior for delimiter-containing paths.
    fs::write(solution.join("app/Fixture.csproj"), PROJECT.replace("</Project>", "<Import Project=\"../../shared/Solution.props\" Condition=\"'$(DesignTimeBuild)' == 'True'\" /></Project>")).unwrap();
    let artifact = analyze_target(&solution, "Fixture.slnx", Some(&external));
    assert!(
        artifact["graph"]["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|node| node["label"] == "FromSolution")
    );
    assert!(
        input_paths(&artifact)
            .iter()
            .any(|path| path == "@imports/Solution.props")
    );
}

/// Real MSBuild evaluation proves hidden imports and explicitly included source
/// files remain required inputs; a filesystem-only test cannot prove the adapter inventory.
#[test]
#[ignore = "requires pinned CallAtlas and installed .NET 11 SDK"]
fn hidden_imports_and_declared_sources_remain_observed() {
    let temporary = tempfile::tempdir().unwrap();
    let root = temporary.path().canonicalize().unwrap();
    project(&root);
    fs::create_dir(root.join(".required")).unwrap();
    fs::write(root.join(".required/Build.props"), "<Project><PropertyGroup><DefineConstants>$(DefineConstants);HIDDEN_INPUT</DefineConstants></PropertyGroup></Project>").unwrap();
    fs::write(
        root.join(".required/Hidden.cs"),
        "public class Hidden { public static int Leaf() => 7; }",
    )
    .unwrap();
    fs::write(root.join("Fixture.csproj"), PROJECT.replace("</Project>", "<Import Project=\".required/Build.props\"/><ItemGroup><Compile Include=\".required/Hidden.cs\" /></ItemGroup></Project>")).unwrap();
    fs::write(
        root.join("App.cs"),
        "public class App { public static int Start() => Hidden.Leaf(); }",
    )
    .unwrap();
    let saved = analyze(&root);
    let paths = input_paths(&saved);
    assert!(
        paths.contains(&"@repo/.required/Build.props".into()),
        "{paths:?}"
    );
    assert!(
        paths.contains(&"@repo/.required/Hidden.cs".into()),
        "{paths:?}"
    );
    fs::write(
        root.join(".required/Hidden.cs"),
        "public class Hidden { public static int Leaf() => 8; }",
    )
    .unwrap();
    let report = artifact::verification::verify(&root, &[("repo".into(), root.clone())]).unwrap();
    assert_eq!(
        report.input_status,
        artifact::verification::InputStatus::Stale
    );
    assert!(
        report
            .reasons
            .iter()
            .any(|reason| reason.path.as_deref() == Some("@repo/.required/Hidden.cs"))
    );
}

#[test]
#[ignore = "requires pinned CallAtlas and installed .NET 11 SDK"]
fn functional_core_auto_uses_roslyn_effects_and_explicit_roles_use_saved_manifest() {
    let temporary = tempfile::tempdir().unwrap();
    let root = temporary.path().canonicalize().unwrap();
    write_functional_core_project(&root);
    let analyzed = analyze(&root);
    let clean = functional_core_query(&root, &Value::Null, json!({"kind":"auto"}));
    assert_functional_core_observation(&clean);
    let manifest = root.join(".codecallnavigator/functional-core.yml");
    assert!(analyzed["graph"]["analysis"]["functional_core"].is_null());
    assert!(
        input_paths(&analyzed)
            .iter()
            .any(|path| path == "@repo/.codecallnavigator/functional-core.yml")
    );

    fs::create_dir_all(manifest.parent().unwrap()).unwrap();
    fs::write(&manifest, "version: 1\ncore: [Core]\nshell: [Shell]\n").unwrap();
    write_effectful_core(&root);
    let analyzed = analyze(&root);
    assert!(
        saved_csharp_effect(&analyzed, "Inputs", "Adjust")
            .unknowns
            .iter()
            .any(|site| site.reason.contains("initializer"))
    );
    assert!(
        saved_csharp_effect(&analyzed, "Pricing", "Tax")
            .known_effects
            .iter()
            .any(|site| site.reason.contains("Console.WriteLine")
                && site.line > 0
                && site.column > 0)
    );
    assert_eq!(
        analyzed["graph"]["analysis"]["functional_core"]["core"],
        json!(["Core"])
    );
    let effectful = functional_core_query(&root, &Value::Null, json!({"kind":"auto"}));
    assert_ne!(
        effectful["result"]["selected"], "functional_core_imperative_shell",
        "{effectful}"
    );
    assert_eq!(
        functional_core_candidate(&effectful["result"])["auto_assessment"]["signature_complete"],
        false,
        "{effectful}"
    );

    fs::write(&manifest, "version: 92\n").unwrap();
    let explicit = functional_core_query(
        &root,
        &effectful["generation"],
        json!({"kind":"explicit","style":"functional_core_imperative_shell"}),
    );
    assert_saved_declared_core(&explicit, &effectful["generation"]);
    let verified = command(&root, "verify", None).output().unwrap();
    let freshness: Value = serde_json::from_slice(&verified.stdout).unwrap();
    assert_eq!(freshness["input_status"], "stale", "{freshness}");
}

fn assert_functional_core_observation(clean: &Value) {
    assert_eq!(
        clean["result"]["selected"], "functional_core_imperative_shell",
        "{clean}"
    );
    let candidate = functional_core_candidate(&clean["result"]);
    assert_eq!(
        candidate["auto_assessment"]["covered_entries"], 1,
        "{clean}"
    );
    let evidence = candidate["auto_assessment"]["observations"]
        .as_array()
        .unwrap();
    assert!(
        evidence.iter().any(|entry| {
            let observation = entry.as_str().unwrap();
            observation.contains("Main") && observation.contains("Decide")
        }),
        "{evidence:?}"
    );
}

fn write_effectful_core(root: &Path) {
    fs::write(
        root.join("Core/Pricing.cs"),
        r#"
public static class Pricing {
    public static int Decide(int value) => Tax(value);
    private static int Tax(int value) {
        System.Console.WriteLine(value);
        return Inputs.Adjust(value);
    }
}
public static partial class Inputs {
    public static int Adjust(int value) => value * 2;
}
"#,
    )
    .unwrap();
    fs::write(
        root.join("Core/Inputs.cs"),
        r#"
public static partial class Inputs {
    static Inputs() { System.Console.WriteLine("Initialization"); }
}
"#,
    )
    .unwrap();
}

fn assert_saved_declared_core(explicit: &Value, generation: &Value) {
    assert_eq!(explicit["generation"], *generation, "{explicit}");
    assert_eq!(
        explicit["result"]["selected"], "functional_core_imperative_shell",
        "{explicit}"
    );
    assert_eq!(
        explicit["result"]["message"],
        "Declared roles · purity unverified"
    );
    let groups = explicit["result"]["groups"].as_array().unwrap();
    assert_eq!(groups.len(), 2, "{explicit}");
    assert!(
        groups.iter().any(|group| {
            group["label"] == "Functional Core"
                && group["members"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|member| member["container"] == "Pricing")
        }),
        "{explicit}"
    );
}

fn write_functional_core_project(root: &Path) {
    fs::write(
        root.join("Fixture.csproj"),
        PROJECT.replace(
            "<TargetFramework>",
            "<OutputType>Exe</OutputType><TargetFramework>",
        ),
    )
    .unwrap();
    fs::create_dir(root.join("Shell")).unwrap();
    fs::create_dir(root.join("Core")).unwrap();
    fs::write(
        root.join("Shell/Program.cs"),
        r#"
public static class Program {
    public static void Main() {
        int result;
        result = Pricing.Decide(20);
        System.Console.WriteLine(result);
    }
}
"#,
    )
    .unwrap();
    fs::write(
        root.join("Core/Pricing.cs"),
        r#"
public static class Pricing {
    public static int Decide(int value) => Tax(value);
    private static int Tax(int value) => value * 2;
}
"#,
    )
    .unwrap();
}

fn functional_core_query(root: &Path, generation: &Value, mode: Value) -> Value {
    let status;
    let generation = if generation.is_null() {
        status = saved_query(root, generation, json!({"kind":"status"}));
        &status["generation"]
    } else {
        generation
    };
    let response = saved_query(
        root,
        generation,
        json!({"kind":"architecture_boundaries","mode":mode,"selection":{"kind":"overview"}}),
    );
    assert!(response["error"].is_null(), "{response}");
    response
}

fn functional_core_candidate(report: &Value) -> &Value {
    report["candidates"]
        .as_array()
        .unwrap()
        .iter()
        .find(|candidate| candidate["style"] == "functional_core_imperative_shell")
        .unwrap()
}

fn saved_csharp_effect(
    artifact: &Value,
    container: &str,
    name: &str,
) -> codecallnavigator_core::architecture::MethodEffect {
    let facts: codecallnavigator_core::architecture::ArchitectureFacts =
        serde_json::from_value(artifact["graph"]["architecture"].clone()).unwrap();
    facts
        .files
        .iter()
        .flat_map(|file| &file.type_declarations)
        .filter(|declaration| declaration.name == container)
        .flat_map(|declaration| &declaration.methods)
        .find(|method| method.name == name)
        .and_then(|method| method.effect.clone())
        .unwrap_or_else(|| panic!("Missing compiler effect metadata for {container}.{name}"))
}
