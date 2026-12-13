#[test]
fn required_repository_paths_exist() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for dir in ["src", "cli", "mcp", "agent", "web", "proto", "formal", "tests"] {
        assert!(root.join(dir).is_dir(), "missing directory: {dir}");
    }
    for file in [".atto.cli.toml", ".atto.mcp.toml", "Cargo.toml"] {
        assert!(root.join(file).is_file(), "missing file: {file}");
    }
}
