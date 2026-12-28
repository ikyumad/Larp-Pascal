#[path = "../build_support/shader_sources.rs"]
mod shader_sources;

#[test]
fn missing_replacement_sources_are_an_error() {
    let root = std::env::temp_dir().join(format!(
        "larp-build-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("system clock after Unix epoch")
            .as_nanos()
    ));
    std::fs::create_dir_all(&root).expect("temporary test directory");
    let missing = root.join("missing-replacement-sources");
    let error = shader_sources::source_files(&missing).unwrap_err();
    let _ = std::fs::remove_dir_all(&root);
    assert!(error.contains("cannot read replacement shader sources"));
    assert!(error.contains(&*missing.to_string_lossy()));
}

#[test]
fn an_error_while_listing_is_an_error() {
    let sources = std::path::Path::new("shaders/replace");
    let entries = vec![
        Ok(sources.join("0123456789abcdef.compute.views")),
        Err(std::io::Error::other("injected read error")),
        Ok(sources.join("fedcba9876543210.pixel.hlsl")),
    ];
    let error = shader_sources::collect_paths(sources, entries.into_iter()).unwrap_err();
    assert!(error.contains("cannot enumerate replacement shader sources"));
    assert!(error.contains("injected read error"));
}

#[test]
fn a_full_listing_keeps_every_path() {
    let sources = std::path::Path::new("shaders/replace");
    let paths = vec![
        sources.join("0123456789abcdef.compute.views"),
        sources.join("fedcba9876543210.pixel.hlsl"),
    ];
    let listed = shader_sources::collect_paths(sources, paths.clone().into_iter().map(Ok)).unwrap();
    assert_eq!(listed, paths);
}

#[test]
fn mentions_follows_includes_and_finds_the_fast_math_define() {
    let root = std::env::temp_dir().join(format!(
        "larp-mentions-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("system clock after Unix epoch")
            .as_nanos()
    ));
    std::fs::create_dir_all(&root).expect("temporary test directory");
    std::fs::write(root.join("a.hlsl"), "#include \"b.hlsli\"\n").unwrap();
    std::fs::write(root.join("b.hlsli"), "#include \"c.hlsli\"\n").unwrap();
    std::fs::write(root.join("c.hlsli"), "#define LARP_FAST_REPLACE 1\n").unwrap();
    let source = std::fs::read_to_string(root.join("a.hlsl")).unwrap();
    let mut read = |p: &std::path::Path| std::fs::read_to_string(p).ok();
    assert!(shader_sources::mentions(&source, &root, "LARP_FAST_REPLACE", &mut read));
    assert!(!shader_sources::mentions(&source, &root, "LARP_OTHER", &mut read));
    let _ = std::fs::remove_dir_all(&root);
    // The real sources: the two FinalGather replacements include fast_math.hlsli.
    let sources = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../shaders/replace");
    let mentions = |name: &str| {
        let source = std::fs::read_to_string(sources.join(name)).unwrap();
        shader_sources::mentions(&source, &sources, "LARP_FAST_REPLACE", &mut |p| std::fs::read_to_string(p).ok())
    };
    assert!(mentions("2dc364df5d3278b8.compute.hlsl"));
    assert!(mentions("940c2635dc1312f4.compute.hlsl"));
    assert!(!mentions("34fb51b8a0312e82.compute.hlsl"));
    assert!(!mentions("f0c91b4d2578f5bf.compute.hlsl"));
}
