use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use i18n_config::{Crate, I18nConfig, I18nConfigError};

fn scratch(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let dir =
        std::env::temp_dir().join(format!("i18n-config-{name}-{}-{nanos}", std::process::id()));
    fs::create_dir_all(&dir).expect("temp dir");
    dir
}

const VALID: &str = "fallback_language = \"en\"\n\n[fluent]\nassets_dir = \"i18n\"\n";

#[test]
fn parses_a_fluent_config() {
    let dir = scratch("valid");
    let path = dir.join("i18n.toml");
    fs::write(&path, VALID).unwrap();
    let config = I18nConfig::from_file(&path).expect("valid config");
    assert_eq!(config.fallback_language.to_string(), "en");
    let fluent = config.fluent.expect("fluent section");
    assert_eq!(fluent.assets_dir, PathBuf::from("i18n"));
    assert!(fluent.domain.is_none());
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn malformed_i18n_toml_is_a_deserialize_error() {
    let dir = scratch("bad-i18n");
    let path = dir.join("i18n.toml");
    fs::write(&path, "fallback_language = [\n").unwrap();
    let err = I18nConfig::from_file(&path).expect_err("malformed toml");
    assert!(
        matches!(err, I18nConfigError::CannotDeserializeToml(ref got, _) if got == &path),
        "unexpected error: {:?}",
        err
    );
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn reads_a_crate_manifest_and_rejects_a_broken_one() {
    let dir = scratch("crate");
    fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    fs::write(dir.join("i18n.toml"), VALID).unwrap();
    let crt = Crate::from(&dir, None, "i18n.toml").expect("valid crate");
    assert_eq!(crt.name, "demo");
    assert_eq!(crt.version, "0.1.0");

    let broken = scratch("broken-crate");
    fs::write(
        broken.join("Cargo.toml"),
        "[package]\nname = \"demo\"\nversion = [\n",
    )
    .unwrap();
    let err = Crate::from(&broken, None, "i18n.toml").expect_err("malformed manifest");
    assert!(
        matches!(err, I18nConfigError::CannotDeserializeToml(ref got, _) if *got == broken.join("Cargo.toml")),
        "unexpected error: {:?}",
        err
    );
    let _ = fs::remove_dir_all(&dir);
    let _ = fs::remove_dir_all(broken);
}
