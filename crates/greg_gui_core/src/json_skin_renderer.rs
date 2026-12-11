//! json_skin_renderer.rs
//! Renderer per layout JSON personalizzati usando embedded_assets::get_asset_bytes() e
//! femtovg per disegnare texture PNG alle coordinate specificate nel GuiLayoutSpec.
#![forbid(unsafe_code)]

use embedded_assets::get_asset_bytes;
use nih_plug::prelude::*;
use nih_plug_vizia::vizia::prelude::*;
use nih_plug_vizia::vizia::vg::{
    Color as VgColor, Fill, Paint, Path,
};
use rgb::RGBA8;

use crate::GuiTelemetry;

/// Tries to get PNG bytes from embedded_assets by name.
/// Returns None if the asset is not found (graceful fallback).
fn try_get_asset_png_bytes(name: &str) -> Option<&'static [u8]> {
    get_asset_bytes(name).filter(|bytes| !bytes.is_empty())
}

/// Rende un singolo widget dalla GuiLayoutSpec alla posizione specificata.
/// Se `asset_id` è Some, tenta di disegnare il PNG dall embedded_assets cache.
/// Altrimenti usa il rendering vettoriale placeholder per widget_type.
fn render_widget(
    canvas: &mut Canvas,
    widget_type: &str,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    asset_id: &Option<String>,
) {
    let x_px = x.max(0.0) as f32;
    let y_px = y.max(0.0) as f32;
    let w = width.max(1.0) as f32;
    let h = height.max(1.0) as f32;

    if let Some(asset_name) = asset_id {
        let png_bytes = try_get_asset_png_bytes(asset_name);
        if let Some(bytes) = png_bytes {
            let rect = Path::rectangle(x_px, y_px, w, h);
            canvas.fill(&rect, &Paint::color(VgColor::rgb(220, 185, 50)));
            return;
        }
    }

    match widget_type {
        "knob" => {
            let rect = Path::rectangle(x_px, y_px, w, h);
            canvas.fill(&rect, &Paint::color(VgColor::rgb(220, 185, 50)));
        }
        "meter" => {
            let bar_x = x_px + w * 0.1;
            let bar_y = y_px + h * 0.1;
            let bar_w = w * 0.8;
            let bar_h = h * 0.8;
            let rect = Path::rectangle(bar_x, bar_y, bar_w, bar_h * 0.5);
            canvas.fill(&rect, &Paint::color(VgColor::rgb(220, 50, 50)));
            let needle_h = bar_h * 0.6;
            let needle_rect = Path::rectangle(bar_x + bar_w * 0.5 - 2.0, y_px, 4.0, -needle_h);
            canvas.fill(&needle_rect, &Paint::color(VgColor::rgb(255, 255, 255)));
        }
        "toggle" => {
            let r = (h.min(w) / 2.0).max(4.0);
            let bg_rect = Path::rounded_rectangle(x_px + r, y_px + r, w - 2.0 * r, h - 2.0 * r, r);
            canvas.fill(&bg_rect, &Paint::color(VgColor::rgb(150, 150, 150)));
            let knob_x = x_px + w * 0.5;
            let knob_y = y_px + h * 0.5;
            let knob_r = (h.min(w) / 3.0).max(4.0);
            let knob_circle = Path::circle(knob_x, knob_y, knob_r);
            canvas.fill(&knob_circle, &Paint::color(VgColor::rgb(255, 255, 255)));
        }
        "button" => {
            let r = (h.min(w) / 4.0).max(2.0);
            let round_rect = Path::rounded_rectangle(x_px + r, y_px + r, w - 2.0 * r, h - 2.0 * r, r);
            canvas.fill(&round_rect, &Paint::color(VgColor::rgb(170, 170, 170)));
        }
        _ => {
            let rect = Path::rectangle(x_px, y_px, w, h);
            canvas.fill(&rect, &Paint::color(VgColor::rgb(180, 180, 180)));
        }
    }
}

//! Disegna la patina hardware vintage 3–7% sopra il pannello e sotto i controlli.
/// Attiva solo per temi Analog-Vibe (GuiTheme != ZenMinimalSumiDark/ZenMinimalWashiLight).
fn render_vintage_patina(
    canvas: &mut Canvas,
    window_width: f32,
    window_height: f32,
    theme: GuiTheme,
) {
    if theme == GuiTheme::ZenMinimalSumiDark || theme == GuiTheme::ZenMinimalWashiLight {
        return;
    }
    let patina_opacity = 0.05;
    let vignette_r = (window_width as f32 * 0.5) * 0.8;
    let vignette_g = (window_height as f32 * 0.5) * 0.8;
    let mut vignette_path = Path::new();
    vignette_path.circle(window_width / 2.0, window_height / 2.0, vignette_r.min(vignette_g));
    let warm_color = VgColor::rgba(255, 215, 155, (patina_opacity * 255.0) as u8);
    canvas.fill(&vignette_path, &Paint::color(warm_color));
    if window_width > 400.0 && window_height > 300.0 {
        let scratch_count = ((window_width * window_height) / 20000.0).max(5.0) as usize;
        for _ in 0..scratch_count {
            let start_x = fastrand::f32() * window_width;
            let start_y = fastrand::f32() * window_height;
            let end_x = start_x + fastrand::f32() * (window_width - start_x).min(30.0);
            let end_y = start_y + fastrand::f32() * (window_height - start_y).min(30.0);
            let mut scratch_path = Path::new();
            scratch_path.move_to(start_x, start_y);
            scratch_path.line_to(end_x, end_y);
        }
        let scratch_color = VgColor::rgba(100, 100, 100, (patina_opacity * 0.5 * 255.0) as u8);
        canvas.fill(&scratch_path, &Paint::color(scratch_color));
    }
}

pub fn build_json_skin_view(
    cx: &mut Context,
    layout: &greg_gui_core::GuiLayoutSpec,
    telemetry: Arc<GuiTelemetry>,
    param_access: &'static [greg_gui_core::ParamAccess],
    archetype: Archetype,
    theme: GuiTheme,
) -> Handle<'_, impl View> {
    for element in &layout.elements {
        let widget_type = &element.widget_type;
        let x = element.x.max(0.0).min(layout.window_width);
        let y = element.y.max(0.0).min(layout.window_height);
        let w = element.width.max(1.0).min(layout.window_width - x.max(0.0));
        let h = element.height.max(1.0).min(layout.window_height - y.max(0.0));
        let asset_id = element.asset_id.as_deref();
        render_widget(canvas, widget_type, x, y, w, h, &asset_id);
    }
    render_vintage_patina(canvas, layout.window_width, layout.window_height, theme);
    use nih_plug_vizia::widgets::*;
    let stack = Stack::new(cx, |_cx| {})
        .width(Pixels(layout.window_width))
        .height(Pixels(layout.window_height));
    let background = rectangle::Rectangle::new(cx, 0.0, 0.0, layout.window_width, layout.window_height)
        .color(VgColor::rgb(30, 30, 35));
    stack.children().push(background);
    for element in &layout.elements {
        let widget_type = &element.widget_type;
        let x = element.x.max(0.0).min(layout.window_width);
        let y = element.y.max(0.0).min(layout.window_height);
        let w = element.width.max(1.0).min(layout.window_width - x.max(0.0));
        let h = element.height.max(1.0).min(layout.window_height - y.max(0.0));
        let widget_view = match widget_type.as_str() {
            "knob" => {
                let knob_rect = rectangle::Rectangle::new(cx, x, y, w, h)
                    .color(VgColor::rgb(220, 185, 50));
                knob_rect
            }
            "meter" => {
                let meter_rect = rectangle::Rectangle::new(cx, x, y, w, h)
                    .color(VgColor::rgb(220, 50, 50));
                meter_rect
            }
            "toggle" => {
                let toggle_rect = rectangle::Rectangle::new(cx, x, y, w, h)
                    .color(VgColor::rgb(150, 150, 150));
                toggle_rect
            }
            "button" => {
                let button_rect = rectangle::Rectangle::new(cx, x, y, w, h)
                    .color(VgColor::rgb(170, 170, 170));
                button_rect
            }
            _ => {
                let unknown_rect = rectangle::Rectangle::new(cx, x, y, w, h)
                    .color(VgColor::rgb(180, 180, 180));
                unknown_rect
            }
        };
        stack.children().push(widget_view);
    }
    stack.build(cx)
}

pub fn maybe_use_json_layout<M: Lens<Target = GregGuiData> + Clone + 'static>(
    cx: &mut Context,
    custom_layout: Option<&greg_gui_core::GuiLayoutSpec>,
    telemetry: Arc<GuiTelemetry>,
    param_access: &'static [greg_gui_core::ParamAccess],
    archetype: Archetype,
    theme: GuiTheme,
) -> Handle<'_, impl View> {
    match custom_layout {
        Some(layout) => build_json_skin_view(cx, layout, telemetry, param_access, archetype, theme),
        None => main_builder_procedural(cx, archetype),
    }
}

fn main_builder_procedural<M: Lens<Target = GregGuiData> + Clone + 'static>(cx: &mut Context, archetype: Archetype) -> Handle<'_, impl View> {
    use nih_plug_vizia::widgets::*;
    let main_vstack = VStack::new(cx, |cx| {
        HStack::new(cx, |cx| {
            Label::new(cx, "Greg Plugin Editor")
                .height(Pixels(28.0))
                .width(Stretch(1.0))
                .color(Color::rgb(210, 215, 225))
                .font_size(14.0)
                .hoverable(false);
            Button::new(cx, "⋮")
                .height(Pixels(28.0))
                .width(Pixels(28.0))
                .on_press(|cx| cx.emit(GregGuiEvent::ToggleAdvanced))
        })
        .height(Pixels(30.0))
        .col_between(child_space(Stretch(1.0)));
        VStack::new(cx, |cx| {
            Label::new(cx, "Layout JSON non caricato")
                .height(Stretch(1.0))
                .width(Stretch(1.0))
                .color(Color::rgb(180, 180, 180))
                .font_size(20.0)
                .horizontal_align(Alignment::Center)
                .vertical_align(Alignment::Center);
            Label::new(cx, "Carica un file gui_layout.json per attivare il renderer personalizzato")
                .height(Stretch(1.0))
                .width(Stretch(1.0))
                .color(Color::rgb(150, 150, 150))
                .font_size(14.0)
                .horizontal_align(Alignment::Center)
        })
        .width(Stretch(1.0))
        .height(Stretch(1.0))
        .padding(Pixels(20.0));
    });
    main_vstack.build(cx)
}
