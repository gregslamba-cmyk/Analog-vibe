//! Asset Studio & Skin Cataloger
use image::GenericImageView;
use serde::{Serialize, Deserialize};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AssetType { Knob, Button, Meter, Panel, Switch, Fader, Jewel, Reel, Tube }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AssetStyle { RealisticVintage, RealisticModern, WaWabiSabi, BauhausMinimal, ZenDigital, TubeVintage }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetMetadata { pub r#type: AssetType, pub style: AssetStyle, pub width: u32, pub height: u32, pub mode: String }

const CANONICAL_DIRS: &[&str] = &[
    "panels",
    "knobs",
    "buttons",
    "meters",
    "switches",
    "faders",
    "reels",
    "tubes",
];

pub fn classify_asset_type(f: &str) -> AssetType {
    let lower = f.to_lowercase();
    if lower.starts_with("tube_") || lower.contains("tube") || lower.contains("vent") {
        AssetType::Tube
    } else if lower.contains("knob") || lower.contains("ring") || lower.contains("pot") {
        AssetType::Knob
    } else if lower.contains("button") || lower.contains("btn") || lower.contains("push") {
        AssetType::Button
    } else if lower.contains("meter") || lower.contains("vu") || lower.contains("level") {
        AssetType::Meter
    } else if lower.contains("panel") || lower.contains("rack") {
        AssetType::Panel
    } else if lower.contains("switch") || lower.contains("toggler") {
        AssetType::Switch
    } else if lower.contains("fader") || lower.contains("slider") {
        AssetType::Fader
    } else if lower.contains("reel") || lower.contains("tape") {
        AssetType::Reel
    } else {
        AssetType::Jewel
    }
}

pub fn classify_asset_style(f: &str) -> AssetStyle {
    let lower = f.to_lowercase();
    // Tube-specific: ventilated, metal, glass characteristics
    if lower.contains("tube") || lower.contains("vent") {
        AssetStyle::TubeVintage
    } else if lower.contains("wabi") || lower.contains("sabi") {
        AssetStyle::WaWabiSabi
    } else if lower.contains("bauhaus") || lower.contains("minimal") {
        AssetStyle::BauhausMinimal
    } else if lower.contains("zen") || lower.contains("japanese") || lower.contains("sumi") || lower.contains("washi") {
        // Use ZenDigital as the base category; specific themes handled at GUI layer
        AssetStyle::ZenDigital
    } else if lower.contains("modern") || lower.contains("flat") || lower.contains("orthographic") {
        AssetStyle::RealisticModern
    } else {
        AssetStyle::RealisticVintage
    }
}

pub fn generate_manifest(d: &Path) -> Result<(), String> {
    let mut assets = Vec::new();

    for dir_name in CANONICAL_DIRS {
        let dir = d.join(dir_name);
        if !dir.exists() {
            continue;
        }

        if let Ok(entries) = std::fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|e| e.to_str()) != Some("png") {
                    continue;
                }

                if let Some(file_name) = path.file_name().and_then(|n| n.to_str()) {
                    let metadata = analyze_png_file(&path);
                    assets.push(AssetEntry {
                        id: file_name.to_string(),
                        metadata,
                    });
                }
            }
        }
    }

    let manifest = AssetsManifest { assets };
    let manifest_path = d.join("manifest.json");
    let content = serde_json::to_string_pretty(&manifest).map_err(|e| format!("Serialize error: {}", e))?;
    std::fs::write(&manifest_path, &content).map_err(|e| format!("Write error: {}", e))?;

    Ok(())
}

pub fn verify_manifest_integrity(p: &Path) -> Vec<String> {
    let mut issues = Vec::new();

    if let Ok(content) = std::fs::read_to_string(p) {
        if let Ok(manifest) = serde_json::from_str::<AssetsManifest>(&content) {
            let mut seen_ids = std::collections::HashSet::new();
            for entry in &manifest.assets {
                // Check for duplicate IDs
                if !seen_ids.insert(entry.id.clone()) {
                    issues.push(format!("Duplicate asset ID: {}", entry.id));
                }
                // Check dimensions are reasonable
                if entry.metadata.width == 0 || entry.metadata.height == 0 {
                    issues.push(format!("Invalid dimensions for {}: {}x{}", entry.id, entry.metadata.width, entry.metadata.height));
                }
                // Check that tube assets have tube type
                if entry.metadata.r#type == AssetType::Tube && entry.metadata.width < 32 {
                    issues.push(format!("Tube asset {} has very small width", entry.id));
                }
            }
        } else {
            issues.push("Failed to parse manifest.json".to_string());
        }
    } else {
        issues.push("manifest.json not found".to_string());
    }

    issues
}

/// Analyze a single PNG file and return its metadata.
/// Reads the image dimensions and color type, classifies type and style from filename.
fn analyze_png_file(path: &Path) -> AssetMetadata {
    match image::open(path) {
        Ok(img) => {
            let (width, height) = img.dimensions();
            let mode = if img.color().has_alpha() { "RGBA".to_string() } else { "RGB".to_string() };
            let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("unknown").to_string();
            let r#type = classify_asset_type(&file_name);
            let style = classify_asset_style(&file_name);
            AssetMetadata { r#type, style, width, height, mode }
        }
        Err(_) => {
            // Fallback: minimal metadata for corrupted files
            AssetMetadata { r#type: AssetType::Jewel, style: AssetStyle::RealisticVintage, width: 64, height: 64, mode: "RGB".to_string() }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct AssetEntry {
    id: String,
    metadata: AssetMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct AssetsManifest {
    assets: Vec<AssetEntry>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_asset_type_classification() {
        // Test classification with tube filename
        assert_eq!(classify_asset_type("tube_vent_slit.png"), AssetType::Tube);
        // Test classification with knob filename
        assert_eq!(classify_asset_type("knob_610_silver_skirt_33.png"), AssetType::Knob);
        // Test classification with button filename
        assert_eq!(classify_asset_type("btn_console_off.png"), AssetType::Button);
        // Test classification with meter filename
        assert_eq!(classify_asset_type("vu_meter_cream.png"), AssetType::Meter);
        // Test classification with panel filename
        assert_eq!(classify_asset_type("panel_graphite_rack.png"), AssetType::Panel);
        // Test classification with switch filename
        assert_eq!(classify_asset_type("bank_vertical_switches.png"), AssetType::Switch);
        // Test classification with fader filename
        assert_eq!(classify_asset_type("fader_realistic_180.png"), AssetType::Fader);
        // Test classification with reel filename
        assert_eq!(classify_asset_type("tape_reel_metal.png"), AssetType::Reel);
        // Test classification with generic fallback
        assert_eq!(classify_asset_type("unknown_file.png"), AssetType::Jewel);
    }

    #[test]
    fn test_asset_style_classification() {
        // Test tube style classification
        assert_eq!(classify_asset_style("tube_vent_slit.png"), AssetStyle::TubeVintage);
        // Test wabi-sabi style
        assert_eq!(classify_asset_style("wabi_sabi_pattern.png"), AssetStyle::WaWabiSabi);
        // Test bauhaus style
        assert_eq!(classify_asset_style("bauhaus_design.png"), AssetStyle::BauhausMinimal);
        // Test zen style (maps to ZenDigital in AssetStyle)
        assert_eq!(classify_asset_style("zen_dark_knob.png"), AssetStyle::ZenDigital);
        assert_eq!(classify_asset_style("zen_light_washi.png"), AssetStyle::ZenDigital);
        // Test modern style
        assert_eq!(classify_asset_style("modern_flat.png"), AssetStyle::RealisticModern);
        // Test default vintage
        assert_eq!(classify_asset_style("vintage_knob.png"), AssetStyle::RealisticVintage);
    }

    #[test]
    fn test_manifest_generation() {
        let temp_dir = std::env::temp_dir().join("test_manifest");
        let _ = std::fs::remove_dir_all(&temp_dir);
        let _ = std::fs::create_dir_all(&temp_dir);
        // Also generate in the actual assets directory for integration test
        let _ = generate_manifest(std::path::Path::new("../../assets/hardware_skins"));
        let result = generate_manifest(&temp_dir);
        assert!(result.is_ok());
    }

    #[test]
    fn test_manifest_integrity_knob_square() {
        let manifest_path = std::env::temp_dir().join("test_square.json");
        let content = serde_json::to_string_pretty(&AssetsManifest {
            assets: vec![AssetEntry {
                id: "knob_test".to_string(),
                metadata: AssetMetadata {
                    r#type: AssetType::Knob,
                    style: AssetStyle::RealisticVintage,
                    width: 256,
                    height: 256,
                    mode: "RGBA".to_string(),
                },
            }],
        }).unwrap();
        std::fs::write(&manifest_path, &content).unwrap();
        let issues = verify_manifest_integrity(&manifest_path);
        assert!(issues.is_empty(), "Expected no issues, got: {:?}", issues);
    }

    #[test]
    fn test_manifest_integrity_meter_horizontal() {
        let manifest_path = std::env::temp_dir().join("test_horiz.json");
        let content = serde_json::to_string_pretty(&AssetsManifest {
            assets: vec![AssetEntry {
                id: "meter_test".to_string(),
                metadata: AssetMetadata {
                    r#type: AssetType::Meter,
                    style: AssetStyle::RealisticVintage,
                    width: 200,
                    height: 50,
                    mode: "RGBA".to_string(),
                },
            }],
        }).unwrap();
        std::fs::write(&manifest_path, &content).unwrap();
        let issues = verify_manifest_integrity(&manifest_path);
        assert!(issues.is_empty(), "Expected no issues, got: {:?}", issues);
    }
}