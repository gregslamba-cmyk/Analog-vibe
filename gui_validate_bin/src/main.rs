use greg_ui_layout::blueprint::{LayoutBlueprint, LayoutElement};
use greg_ui_layout::design_critique::DesignCritiqueAuditor;

fn main() {
    // Direct layout blueprints based on the gui_layout.json files
    let layouts = [
        (
            "plugins/greg_fet_comp/gui_layout.json",
            LayoutBlueprint::new(920.0, 360.0)
                .add_element(LayoutElement { name: "INPUT", widget_bounds: greg_ui_layout::layer_stack::Rect { x: 36.0, y: 60.0, w: 84.0, h: 84.0 }, image_bounds: None, native_png_size: None, label_bounds: None, value_bounds: None })
                .add_element(LayoutElement { name: "OUTPUT", widget_bounds: greg_ui_layout::layer_stack::Rect { x: 144.0, y: 60.0, w: 84.0, h: 84.0 }, image_bounds: None, native_png_size: None, label_bounds: None, value_bounds: None })
                .add_element(LayoutElement { name: "ATTACK", widget_bounds: greg_ui_layout::layer_stack::Rect { x: 36.0, y: 160.0, w: 72.0, h: 72.0 }, image_bounds: None, native_png_size: None, label_bounds: None, value_bounds: None })
                .add_element(LayoutElement { name: "RELEASE", widget_bounds: greg_ui_layout::layer_stack::Rect { x: 144.0, y: 160.0, w: 72.0, h: 72.0 }, image_bounds: None, native_png_size: None, label_bounds: None, value_bounds: None })
                .add_element(LayoutElement { name: "RATIO", widget_bounds: greg_ui_layout::layer_stack::Rect { x: 300.0, y: 60.0, w: 180.0, h: 80.0 }, image_bounds: None, native_png_size: None, label_bounds: None, value_bounds: None })
                .add_element(LayoutElement { name: "Meter", widget_bounds: greg_ui_layout::layer_stack::Rect { x: 500.0, y: 60.0, w: 200.0, h: 100.0 }, image_bounds: None, native_png_size: None, label_bounds: None, value_bounds: None })
                .add_element(LayoutElement { name: "GR", widget_bounds: greg_ui_layout::layer_stack::Rect { x: 500.0, y: 180.0, w: 220.0, h: 145.0 }, image_bounds: None, native_png_size: None, label_bounds: None, value_bounds: None })
        ),
        (
            "plugins/greg-a2a/gui_layout.json",
            LayoutBlueprint::new(920.0, 360.0)
                .add_element(LayoutElement { name: "GAIN", widget_bounds: greg_ui_layout::layer_stack::Rect { x: 40.0, y: 80.0, w: 100.0, h: 100.0 }, image_bounds: None, native_png_size: None, label_bounds: None, value_bounds: None })
                .add_element(LayoutElement { name: "PEAK REDUCTION", widget_bounds: greg_ui_layout::layer_stack::Rect { x: 160.0, y: 80.0, w: 100.0, h: 100.0 }, image_bounds: None, native_png_size: None, label_bounds: None, value_bounds: None })
                .add_element(LayoutElement { name: "Analog Vu Meter", widget_bounds: greg_ui_layout::layer_stack::Rect { x: 300.0, y: 40.0, w: 220.0, h: 145.0 }, image_bounds: None, native_png_size: None, label_bounds: None, value_bounds: None })
                .add_element(LayoutElement { name: "Tube Glow Window", widget_bounds: greg_ui_layout::layer_stack::Rect { x: 540.0, y: 80.0, w: 100.0, h: 80.0 }, image_bounds: None, native_png_size: None, label_bounds: None, value_bounds: None })
                .add_element(LayoutElement { name: "Compress/Limit", widget_bounds: greg_ui_layout::layer_stack::Rect { x: 660.0, y: 80.0, w: 120.0, h: 40.0 }, image_bounds: None, native_png_size: None, label_bounds: None, value_bounds: None })
                .add_element(LayoutElement { name: "T4 Cell", widget_bounds: greg_ui_layout::layer_stack::Rect { x: 800.0, y: 80.0, w: 100.0, h: 40.0 }, image_bounds: None, native_png_size: None, label_bounds: None, value_bounds: None })
        ),
        (
            "plugins/greg_vca_bus_comp/gui_layout.json",
            LayoutBlueprint::new(920.0, 360.0)
                .add_element(LayoutElement { name: "THRESHOLD", widget_bounds: greg_ui_layout::layer_stack::Rect { x: 40.0, y: 80.0, w: 80.0, h: 80.0 }, image_bounds: None, native_png_size: None, label_bounds: None, value_bounds: None })
                .add_element(LayoutElement { name: "RATIO", widget_bounds: greg_ui_layout::layer_stack::Rect { x: 140.0, y: 80.0, w: 80.0, h: 80.0 }, image_bounds: None, native_png_size: None, label_bounds: None, value_bounds: None })
                .add_element(LayoutElement { name: "ATTACK", widget_bounds: greg_ui_layout::layer_stack::Rect { x: 240.0, y: 80.0, w: 80.0, h: 80.0 }, image_bounds: None, native_png_size: None, label_bounds: None, value_bounds: None })
                .add_element(LayoutElement { name: "RELEASE", widget_bounds: greg_ui_layout::layer_stack::Rect { x: 340.0, y: 80.0, w: 80.0, h: 80.0 }, image_bounds: None, native_png_size: None, label_bounds: None, value_bounds: None })
                .add_element(LayoutElement { name: "MAKEUP", widget_bounds: greg_ui_layout::layer_stack::Rect { x: 440.0, y: 80.0, w: 80.0, h: 80.0 }, image_bounds: None, native_png_size: None, label_bounds: None, value_bounds: None })
                .add_element(LayoutElement { name: "Analog Vu Meter", widget_bounds: greg_ui_layout::layer_stack::Rect { x: 540.0, y: 40.0, w: 220.0, h: 145.0 }, image_bounds: None, native_png_size: None, label_bounds: None, value_bounds: None })
                .add_element(LayoutElement { name: "THRUST", widget_bounds: greg_ui_layout::layer_stack::Rect { x: 40.0, y: 200.0, w: 80.0, h: 40.0 }, image_bounds: None, native_png_size: None, label_bounds: None, value_bounds: None })
                .add_element(LayoutElement { name: "LINK", widget_bounds: greg_ui_layout::layer_stack::Rect { x: 140.0, y: 200.0, w: 80.0, h: 40.0 }, image_bounds: None, native_png_size: None, label_bounds: None, value_bounds: None })
                .add_element(LayoutElement { name: "TYPE", widget_bounds: greg_ui_layout::layer_stack::Rect { x: 240.0, y: 200.0, w: 80.0, h: 40.0 }, image_bounds: None, native_png_size: None, label_bounds: None, value_bounds: None })
        ),
    ];
    
    let auditor = DesignCritiqueAuditor::new(920.0, 360.0);
    
    for (path, bp) in layouts.iter() {
        println!("
=== Validating {} ===", path);
        
        // Run all 5 checks
        let checks = [
            ("Panel coverage", bp.check_panel_coverage()),
            ("Aspect ratio", bp.check_aspect_ratio()),
            ("Text-image collision", bp.check_text_image_collision()),
            ("Needle containment", bp.check_needle_containment()),
            ("Minimum control scale", bp.check_minimum_control_scale()),
        ];
        
        for (check_name, result) in checks.iter() {
            match result {
                Ok(_) => println!("  {}: OK", check_name),
                Err(e) => println!("  {}: FAIL - {:?}", check_name, e),
            }
        }
        
        match bp.audit_blueprint() {
            Ok(_) => println!("  Full audit: PASS"),
            Err(e) => println!("  Full audit: FAIL - {:?}", e),
        }
        println!();
    }
}
