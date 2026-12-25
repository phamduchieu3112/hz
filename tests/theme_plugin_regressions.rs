use zalo_rust::theme_plugin::*;

#[test]
fn builtin_seasonal_themes_meet_wcag_aa_and_declare_decorations() {
    let builtins = builtin_manifests();
    let xmas = builtins
        .iter()
        .find(|m| m.id == "christmas")
        .expect("christmas");
    assert!(xmas
        .decorations
        .iter()
        .any(|d| d.kind == DecorationKind::Snowman));
    assert!(xmas
        .decorations
        .iter()
        .any(|d| d.kind == DecorationKind::SantaSleigh));
    assert!(xmas
        .decorations
        .iter()
        .any(|d| d.kind == DecorationKind::PineTree));
    assert!(xmas
        .decorations
        .iter()
        .any(|d| d.kind == DecorationKind::GarlandLights));

    let tet = builtins.iter().find(|m| m.id == "tet").expect("tet");
    assert!(tet
        .decorations
        .iter()
        .any(|d| d.kind == DecorationKind::TetLanterns));
    assert!(tet
        .decorations
        .iter()
        .any(|d| d.kind == DecorationKind::ApricotBranch));

    assert!(builtins.iter().any(|m| m.id == "mid_autumn"));

    for m in builtins.iter().filter(|m| m.id != "default") {
        for (mode, map) in [("dark", &m.palette.dark), ("light", &m.palette.light)] {
            let fg = parse_hex_rgb(map.get("text_primary").expect("text_primary")).expect("fg");
            let bg = parse_hex_rgb(map.get("bg_chat_canvas").expect("bg_chat_canvas")).expect("bg");
            let ratio = contrast_ratio_rgb(fg, bg);
            assert!(
                ratio >= 4.5,
                "theme {} ({mode}) contrast {ratio:.2} < 4.5",
                m.id
            );
        }
    }
}

#[test]
fn plugin_loader_discovers_modular_plugins_and_blocks_unsafe_entries() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let themes_dir = tmp.path().join("themes");
    let plugins_dir = tmp.path().join("plugins");
    let mod_ok = plugins_dir.join("quick-notes");
    let mod_bad = plugins_dir.join("evil-mod");
    std::fs::create_dir_all(&mod_ok).expect("mkdir ok");
    std::fs::create_dir_all(&mod_bad).expect("mkdir bad");

    std::fs::write(
        mod_ok.join("plugin.json"),
        r#"{
            "schema_version": 1,
            "id": "quick-notes",
            "name": "Ghi chú nhanh",
            "author": "Community",
            "kind": "quick_reply",
            "capabilities": ["quick_replies"],
            "entry": "replies.json"
        }"#,
    )
    .expect("write ok plugin");

    std::fs::write(
        mod_bad.join("plugin.json"),
        r#"{
            "schema_version": 1,
            "id": "evil-mod",
            "name": "Evil",
            "kind": "slash_command",
            "entry": "../../session.json"
        }"#,
    )
    .expect("write bad plugin");

    let reg = ThemeRegistry::load(&themes_dir);
    let loader = PluginLoader::discover(&plugins_dir, &reg);
    assert!(loader
        .modules
        .iter()
        .any(|m| m.manifest.id == "quick-notes"));
    assert!(!loader.modules.iter().any(|m| m.manifest.id == "evil-mod"));
    assert!(loader.warnings.iter().any(|w| w.contains("không an toàn")));
}
