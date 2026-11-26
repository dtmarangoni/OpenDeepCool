//! The helper takes the workspace's lints but one: `unsafe_code` is `deny` here, so that its two
//! modules with `unsafe` code may allow it, where every other crate has `forbid` (Phase 6 plan,
//! Task 9). Cargo refuses `lints.workspace = true` beside a lint of the crate's own, so the crate
//! repeats the others, and this test keeps the two lists alike (Phase 12 Rust review, RST-04).

use std::fs;
use std::path::Path;

/// A manifest's `[lints]` tables, or the workspace's `[workspace.lints]`.
fn lints(manifest: &Path, workspace: bool) -> toml::Table {
    let text = fs::read_to_string(manifest).expect("the manifest");
    let mut table: toml::Table = text.parse().expect("TOML");
    if workspace {
        table = table
            .remove("workspace")
            .and_then(|w| w.as_table().cloned())
            .expect("a [workspace] table");
    }
    table
        .remove("lints")
        .and_then(|l| l.as_table().cloned())
        .expect("a lints table")
}

#[test]
fn the_crate_has_the_workspace_s_lints_with_unsafe_code_denied_not_forbidden() {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut ours = lints(&crate_dir.join("Cargo.toml"), false);
    let mut theirs = lints(&crate_dir.join("../../Cargo.toml"), true);
    let unsafe_code = |table: &mut toml::Table| {
        table
            .get_mut("rust")
            .and_then(toml::Value::as_table_mut)
            .and_then(|rust| rust.remove("unsafe_code"))
            .and_then(|level| level.as_str().map(str::to_owned))
    };
    assert_eq!(unsafe_code(&mut ours).as_deref(), Some("deny"));
    assert_eq!(unsafe_code(&mut theirs).as_deref(), Some("forbid"));
    assert_eq!(
        ours, theirs,
        "crates/odc-gpu-rank/Cargo.toml's lints differ from the workspace's"
    );
}
