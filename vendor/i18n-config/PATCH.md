# Vendored i18n-config 0.4.8

KaKa patches the crates.io crate so the Fluent macros do not link unmaintained
`basic-toml` 0.1.10 (`RUSTSEC-2026-0374`). This is not a new i18n stack.

## Provenance

Started from the published crate `i18n-config` 0.4.8.

| | |
|---|---|
| crates.io checksum | `3e06b90c8a0d252e203c94344b21e35a30f3a3a85dc7db5af8f8df9f3e0c63ef` |
| Upstream git | `ae88dc79fda061e1bbf96b8d8e8fe8d23f1e52e7` (`i18n-config/` in kellpossible/cargo-i18n) |
| License | MIT, `LICENSE.txt`, Copyright 2020 Luke Frisken |

`Cargo.lock`, `.cargo_vcs_info.json` and `.gitignore` from the crate tarball are not
shipped. The manifest here is standalone: the published `Cargo.toml` used the
upstream workspace, which KaKa does not share. `publish` is false so this copy
cannot be uploaded.

## Diff from 0.4.8

1. Dependency `basic-toml` 0.1 replaced with `toml` `=1.2.1` (already in KaKa's lock).
2. `src/lib.rs`: `basic_toml::Error` is `toml::de::Error`. Both `basic_toml::from_str`
   calls are `toml::from_str`. The calls are `Crate::from` (a `Cargo.toml`) and
   `I18nConfig::from_file` (an `i18n.toml`).
3. `tests/parse.rs` covers a valid config, a malformed `i18n.toml`, and both
   outcomes for `Crate::from`. The published crate had no tests.
4. An empty `[workspace]` table, and `vendor/i18n-config` in the KaKa workspace
   `exclude` list, so Cargo does not treat this copy as a KaKa member.

`i18n-embed-fl` and `i18n-embed-impl` only display `I18nConfigError`. They do not
name `basic_toml::Error`. No other file in the crate mentioned `basic_toml`.

## Remove this copy when

A published `i18n-config` that KaKa's macros accept (`^0.4.7`) no longer depends
on `basic-toml`. Then delete `vendor/i18n-config` and the `[patch.crates-io]`
entry together, run `cargo update -p i18n-config`, and confirm `Cargo.lock` has
no `basic-toml` and no path override. Do not delete one without the other.
