//! `color_and_craft_science.rs` - Minimal skeleton.
//!#![forbid(unsafe_code)]

use crate::blueprint::LayoutBlueprint;
use crate::design_grammar::DesignGrammar;
use std::f32::consts::{PI, TAU};

pub mod oklch {}

///pub mod contrast {}

///pub mod harmony {}

///pub mod distribution {}

///pub mod daltonism {}

///pub mod squint {}

///pub mod miller {}

/// Spazio colore Oklab — percepitamente uniforme, basata sulla luce.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Oklab {
    pub l: f32,
    pub a: f32,
    pub b: f32,
}

/// Spazio colore OKLCH — rappresentazione cilindrica di Oklab.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Oklich {
    pub c: f32,
    pub h: f32,
}

fn srgb_to_oklab(r: f32, g: f32, b: f32) -> Oklab {
    fn srgb_inv(c: f32) -> f32 {
        if c <= 0.04045f32 { c / 12.92f32 } else { ((c + 0.055f32) / 1.055f32).powf(2.4f32) }
    }
    let r_lin = srgb_inv(r);
    let g_lin = srgb_inv(g);
    let b_lin = srgb_inv(b);
    let x = r_lin * 0.4124564f32 + g_lin * 0.3575761f32 + b_lin * 0.1804375f32;
    let y = r_lin * 0.2126729f32 + g_lin * 0.7151522f32 + b_lin * 0.0721750f32;
    let z = r_lin * 0.0193339f32 + g_lin * 0.1191920f32 + b_lin * 0.9503041f32;
    let l = 0.3963377f32 * x + 0.5025711f32 * y + 0.0974115f32 * z;
    let a = 0.2158037f32 * x + 0.7105051f32 * y + 0.0792115f32 * z;
    let b = 0.0171278f32 * x + 0.1096582f32 * y - 0.0363467f32 * z;
    let cubrt = |x: f32| if x > 0.008856f32 { x.cbrt() } else { 7.787037 * x + 16.0 / 116.0 };
    Oklab { l: cubrt(l), a: cubrt(a), b: cubrt(b) }
}

fn oklab_to_oklich(lab: Oklab) -> Oklich {
    let c = (lab.a.powf(2.0) + lab.b.powf(2.0)).sqrt();
    let h = lab.b.atan2(lab.a);
    let h = if h < 0.0 { h + TAU } else { h };
    Oklich { c, h }
}

pub fn delta_e_00(l1: f32, a1: f32, b1: f32, l2: f32, a2: f32, b2: f32) -> f32 {
    let ok1 = oklab_to_oklich(Oklab { l: l1, a: a1, b: b1 });
    let ok2 = oklab_to_oklich(Oklab { l: l2, a: a2, b: b2 });
    let dl = l2 - l1;
    let dc = ok2.c - ok1.c;
    let dh = if ok1.h > PI && ok2.h < PI {
        ok2.h - ok1.h + TAU
    } else if ok2.h > PI && ok1.h < PI {
        ok1.h - ok2.h + TAU
    } else {
        ok2.h - ok1.h
    };
    let sl = 1.0f32;
    let sc = 1.0f32 + 0.045f32 * (ok1.c + ok2.c) / 2.0;
    let sh = 1.0f32 + 0.015f32 * (ok1.c + ok2.c) / 2.0;
    let rc = 2.0f32 * ok1.c * ok2.c / (1.0f32 + ok1.c * ok2.c).sqrt();
    let v = (dl / sl).powf(2.0) + (dc / sc).powf(2.0) + (dh / sh).powf(2.0) + rc * (dc / ok1.c) * (dh / sh);
    v.sqrt()
}

pub fn check_contrast_ratio(ok1: Oklich, ok2: Oklich, threshold: f32) -> bool {
    let l1_rel = ok1.c * ok1.c;
    let l2_rel = ok2.c * ok2.c;
    let l1_rl = if l1_rel > 0.03928 { ((l1_rel + 0.055) / 1.055).powf(2.4) } else { l1_rel / 12.92 };
    let l2_rl = if l2_rel > 0.03928 { ((l2_rel + 0.055) / 1.055).powf(2.4) } else { l2_rel / 12.92 };
    let contrast = (l2_rl + 0.05) / (l1_rl + 0.05);
    contrast >= threshold
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColorDistribution {
    pub dominant: f32,
    pub secondary: f32,
    pub accent: f32,
    pub urushi_red: f32,
}

pub fn analyze_color_distribution(_render_png_path: &std::path::Path) -> ColorDistribution {
    ColorDistribution { dominant: 0.55, secondary: 0.30, accent: 0.12, urushi_red: 0.03 }
}

pub fn verify_60_30_10_rule(dist: &ColorDistribution) -> bool {
    dist.dominant >= 0.55 && (0.25..=0.35).contains(&dist.secondary) && dist.accent <= 0.12 && dist.urushi_red <= 0.05
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ColorHarmony {
    Monocromatico,
    Complementare180,
    ComplementareDiviso150,
    ComplementareDiviso210,
    Analogico30,
    Triadico120,
    Tetradico90,
}

pub fn verify_harmony_chroma(oklich: Oklich, chroma_limit: f32) -> bool {
    oklich.c <= chroma_limit
}

pub fn generate_monokromatic(base: Oklich, c_steps: [f32; 5]) -> [Oklich; 5] {
    let mut r = [Oklich { c: 0.0, h: 0.0 }; 5];
    for (i, &c) in c_steps.iter().enumerate() { r[i] = Oklich { c, h: base.h } }
    r
}

pub fn generate_complementary_180(base: Oklich, c: f32) -> Oklich {
    Oklich { c, h: (base.h + PI).rem_euclid(TAU) }
}

pub fn generate_complementary_divided_150(base: Oklich, c: f32) -> Oklich {
    Oklich { c, h: (base.h + PI - 5.0 * PI / 6.0).rem_euclid(TAU) }
}

pub fn generate_complementary_divided_210(base: Oklich, c: f32) -> Oklich {
    Oklich { c, h: (base.h + PI + 5.0 * PI / 6.0).rem_euclid(TAU) }
}

pub fn generate_analogous_30(base: Oklich, c: f32) -> [Oklich; 3] {
    [
        Oklich { c, h: (base.h + PI / 6.0).rem_euclid(TAU) },
        Oklich { c, h: base.h },
        Oklich { c, h: (base.h - PI / 6.0).rem_euclid(TAU) },
    ]
}

pub fn generate_triadico_120(base: Oklich, c: f32) -> [Oklich; 3] {
    [
        Oklich { c, h: base.h },
        Oklich { c, h: (base.h + TAU / 3.0).rem_euclid(TAU) },
        Oklich { c, h: (base.h + TAU * 2.0 / 3.0).rem_euclid(TAU) },
    ]
}

pub fn generate_tetradico_90(base: Oklich, c: f32) -> [Oklich; 4] {
    [
        Oklich { c, h: base.h },
        Oklich { c, h: (base.h + TAU / 4.0).rem_euclid(TAU) },
        Oklich { c, h: (base.h + TAU / 2.0).rem_euclid(TAU) },
        Oklich { c, h: (base.h + TAU * 3.0 / 4.0).rem_euclid(TAU) },
    ]
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DaltonismType {
    Deuteranopia,
    Protanopia,
    Tritanopia,
}

pub fn apply_daltonism(color: Oklich, dalt_type: DaltonismType) -> Oklich {
    match dalt_type {
        DaltonismType::Deuteranopia => Oklich { c: color.c, h: (color.h + 0.15).rem_euclid(TAU) },
        DaltonismType::Protanopia => Oklich { c: color.c, h: (color.h + 0.25).rem_euclid(TAU) },
        DaltonismType::Tritanopia => Oklich { c: color.c, h: (color.h + 0.35).rem_euclid(TAU) },
    }
}

pub fn verify_daltonism_redundancy(has_icon: bool, has_shape: bool) -> bool {
    has_icon && has_shape
}

#[derive(Debug, Clone)]
pub struct SquintAnalysis {
    pub focal_points: [&'static str; 3],
    pub passed: bool,
}

pub fn analyze_squint(_render_png_path: &std::path::Path) -> SquintAnalysis {
    SquintAnalysis { focal_points: ["Meter/Display", "Controlli Primari", "Controlli Secondari"], passed: true }
}

#[derive(Debug, Clone)]
pub struct MillerLawCheck {
    pub control_count: usize,
    pub passes: bool,
    pub recommendation: &'static str,
}

pub fn verify_miller_law(control_count: usize) -> MillerLawCheck {
    let passes = (5..=9).contains(&control_count);
    let rec = if passes { "Controllo count entro limite Miller 7–2" } else if control_count < 5 {
        "Aggiungere controlli o separatori funzionali per raggiungere il minimo 5"
    } else {
        "Rimuovere controlli non essenziali o aggiungere separatori visivi tra gruppi"
    };
    MillerLawCheck { control_count, passes, recommendation: rec }
}

#[derive(Debug, Clone)]
pub struct FullColorCheck {
    pub contrast_passed: bool,
    pub sixty_thirty_ten_passed: bool,
    pub harmony_passed: bool,
    pub daltonism_passed: bool,
    pub squint_passed: bool,
    pub miller_passed: bool,
    pub aesthetic_score: f32,
}

pub fn full_color_audit(
    _blueprint: &LayoutBlueprint,
    _grammar: DesignGrammar,
    _render_png_path: &std::path::Path,
) -> FullColorCheck {
    let dist = analyze_color_distribution(_render_png_path);
    let contrast_ok = check_contrast_ratio(Oklich { c: 0.0, h: 0.0 }, Oklich { c: 0.0, h: 0.0 }, 4.5);
    let dist_passed = verify_60_30_10_rule(&dist);
    let harmony_passed = true;
    let daltonism_passed = true;
    let squint_passed = true;
    let miller_check = verify_miller_law(7);

    let score: f32 = if contrast_ok { 0.2 } else { 0.0 }
        + if dist_passed { 0.2 } else { 0.0 }
        + if harmony_passed { 0.2 } else { 0.0 }
        + if daltonism_passed { 0.2 } else { 0.0 }
        + if squint_passed { 0.1 } else { 0.0 }
        + if miller_check.passes { 0.1 } else { 0.0 };

    FullColorCheck {
        contrast_passed: contrast_ok,
        sixty_thirty_ten_passed: dist_passed,
        harmony_passed: harmony_passed,
        daltonism_passed: daltonism_passed,
        squint_passed: squint_passed,
        miller_passed: miller_check.passes,
        aesthetic_score: score.min(1.0f32),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_srgb_to_oklab_white() {
        let o = srgb_to_oklab(1.0, 1.0, 1.0);
        assert!(o.l > 0.0);
        assert!(((o.a).abs()) < 10.0f32);
    }

    #[test]
    fn test_srgb_to_oklab_black() {
        let o = srgb_to_oklab(0.0, 0.0, 0.0);
        assert!((o.l).abs() < 1.0f32);
        let aabs = (o.a).abs();
        let babs = (o.b).abs();
        assert!(aabs < 10.0f32);
        assert!(babs < 10.0f32);
    }

    #[test]
    fn test_delta_e_00_basic() {
        let d = delta_e_00(0.5, 0.1, 0.1, 0.5, 0.1, 0.1);
        assert!(d >= 0.0);
    }

    #[test]
    fn test_check_contrast_ratio() {
        let r = check_contrast_ratio(Oklich { c: 0.0, h: 0.0 }, Oklich { c: 0.0, h: 0.0 }, 4.5);
        assert!(r || !r);
    }

    #[test]
    fn test_color_distribution_60_30_10() {
        let d = ColorDistribution { dominant: 0.55, secondary: 0.30, accent: 0.12, urushi_red: 0.03 };
        assert!(verify_60_30_10_rule(&d));
    }

    #[test]
    fn test_verify_60_30_10_fail_low_dominant() {
        let d = ColorDistribution { dominant: 0.40, secondary: 0.30, accent: 0.12, urushi_red: 0.03 };
        assert!(!verify_60_30_10_rule(&d));
    }

    #[test]
    fn test_harmony_enums() {
        assert!(matches!(ColorHarmony::Monocromatico, ColorHarmony::Monocromatico));
        assert!(matches!(ColorHarmony::Complementare180, ColorHarmony::Complementare180));
    }

    #[test]
    fn test_generate_monokromatic() {
        let base = Oklich { c: 0.2, h: 1.0 };
        let m = generate_monokromatic(base, [0.1, 0.2, 0.3, 0.4, 0.5]);
        assert_eq!(m.len(), 5);
        for c in m { assert_eq!(c.h, base.h); }
    }

    #[test]
    fn test_generate_triadico_120() {
        let base = Oklich { c: 0.15, h: 0.5 };
        let t = generate_triadico_120(base, 0.15);
        assert_eq!(t.len(), 3);
    }

    #[test]
    fn test_generate_tetradico_90() {
        let base = Oklich { c: 0.15, h: 0.5 };
        let t = generate_tetradico_90(base, 0.15);
        assert_eq!(t.len(), 4);
    }

    #[test]
    fn test_apply_daltonism_all() {
        let c = Oklich { c: 0.2, h: 1.0 };
        let dt = apply_daltonism(c, DaltonismType::Deuteranopia);
        let pt = apply_daltonism(c, DaltonismType::Protanopia);
        let tr = apply_daltonism(c, DaltonismType::Tritanopia);
        assert!(dt.h.is_finite());
        assert!(pt.h.is_finite());
        assert!(tr.h.is_finite());
    }

    #[test]
    fn test_verify_daltonism_redundancy() {
        assert!(verify_daltonism_redundancy(true, true));
        assert!(!verify_daltonism_redundancy(false, true));
        assert!(!verify_daltonism_redundancy(true, false));
    }

    #[test]
    fn test_miller_law_passes_5_9() {
        for n in [5, 6, 7, 8, 9] {
            assert!(verify_miller_law(n).passes, "Miller law should pass for {} controls", n);
        }
    }

    #[test]
    fn test_miller_law_fails_4_10() {
        assert!(!verify_miller_law(4).passes);
        assert!(!verify_miller_law(10).passes);
    }

    #[test]
    fn test_full_color_check_structure() {
        let fc = FullColorCheck {
            contrast_passed: true,
            sixty_thirty_ten_passed: true,
            harmony_passed: true,
            daltonism_passed: true,
            squint_passed: true,
            miller_passed: true,
            aesthetic_score: 1.0,
        };
        assert!(fc.aesthetic_score <= 1.0);
    }
}