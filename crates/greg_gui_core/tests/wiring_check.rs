use greg_gui_core::embedded_assets;

#[test]
fn embedded_assets_and_layout_wiring_must_exist() {
    let bytes = embedded_assets::get_asset_bytes("panel_graphite_rack.png");
    assert!(bytes.is_some(), "embedded_assets::get_asset_bytes deve risolvere panel_graphite_rack.png");
    let json = include_str!("../../../plugins/greg_fet_comp/gui_layout.json");
    assert!(greg_gui_core::validate_and_preview_layout_json(json), "greg_gui_core deve esporre e validare il renderer JSON PNG");
}
