// Copyright 2025 Oxide Computer Company

#[test]
fn test_help() {
    assert_cmd::cargo::cargo_bin_cmd!()
        .arg("progenitor")
        .arg("--help")
        .assert()
        .success()
        .stdout(expectorate::eq_file_or_panic("tests/data/test_help.stdout"));
}

#[test]
fn open_string_enum_flag_reaches_generated_crate() {
    let output =
        std::env::temp_dir().join(format!("progenitor-open-enums-cli-{}", std::process::id(),));
    let result = std::panic::catch_unwind(|| {
        assert_cmd::cargo::cargo_bin_cmd!()
            .args([
                "progenitor",
                "--input",
                "tests/data/open_string_enums.json",
                "--output",
                output.to_str().unwrap(),
                "--name",
                "open-enums-cli-fixture",
                "--version",
                "0.0.0",
                "--open-string-enums",
                "--include-client",
                "true",
            ])
            .assert()
            .success();
        let source = std::fs::read_to_string(output.join("src/lib.rs")).unwrap();
        assert!(source.contains("Unknown(::std::string::String)"));
        assert!(source.contains("provider: &'a types::ProviderKind"));
    });
    let _ = std::fs::remove_dir_all(output);
    result.unwrap();
}

#[test]
fn cli_metadata_is_valid_toml_and_flags_reach_codegen() {
    let temp = std::env::temp_dir().join(format!("progenitor-sdk-cli-{}", std::process::id()));
    let result = std::panic::catch_unwind(|| {
        let description = "Client for \"SDK\"\nsecond line";
        assert_cmd::cargo::cargo_bin_cmd!()
            .args([
                "progenitor",
                "--input",
                "tests/data/open_string_enums.json",
                "--output",
                temp.to_str().unwrap(),
                "--name",
                "fixture",
                "--version",
                "0.1.0",
                "--non-exhaustive",
                "--require-explicit-nullable",
                "--redact-sensitive-debug",
                "--injectable-hooks",
                "--include-client",
                "false",
                "--lib-name",
                "fixture_core",
                "--description",
                description,
                "--repository",
                "https://example.com/sdk",
                "--keyword",
                "sdk",
                "--keyword",
                "api",
                "--publish-registry",
                "one",
                "--publish-registry",
                "two",
                "--serde-json-raw-value",
                "--client-version",
                "=0.14.0",
                "--rust-version",
                "1.88",
                "--readme",
                "README.md",
            ])
            .assert()
            .success();
        let manifest = std::fs::read_to_string(temp.join("Cargo.toml"))
            .unwrap()
            .parse::<toml_edit::DocumentMut>()
            .unwrap();
        assert_eq!(manifest["lib"]["name"].as_str(), Some("fixture_core"));
        let package = &manifest["package"];
        assert_eq!(package["description"].as_str(), Some(description));
        assert_eq!(
            package["repository"].as_str(),
            Some("https://example.com/sdk")
        );
        for (key, expected) in [("keywords", ["sdk", "api"]), ("publish", ["one", "two"])] {
            assert_eq!(
                package[key]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v.as_str().unwrap())
                    .collect::<Vec<_>>(),
                expected
            );
        }
        assert_eq!(
            manifest["dependencies"]["serde_json"]["features"]
                .as_array()
                .unwrap()
                .get(0)
                .unwrap()
                .as_str(),
            Some("raw_value")
        );
        assert_eq!(
            manifest["dependencies"]["progenitor-client"].as_str(),
            Some("=0.14.0")
        );
        let code = std::fs::read_to_string(temp.join("src/lib.rs")).unwrap();
        assert!(code.contains("#[non_exhaustive]"));
        assert!(code.contains("pub trait CoreRequestExecutor"));
    });
    let _ = std::fs::remove_dir_all(&temp);
    result.unwrap();
}
