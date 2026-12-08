//! Scienza del design e grammatiche visive per i pannelli hardware.
//!
//! Definisce `DesignGrammar` con le tre grammatiche dello studio:
//! `AnalogIndustrial`, `WaWabiSabi` e `MinimalStudio`, ognuna con le proprie
//! regole matematiche di validazione (senza valori di default arbitrari).

#![forbid(unsafe_code)]

/// Griglia di riferimento in pixel (base 4 px, passo doppio 8 px).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GridSpec {
    pub base_px: f32,
    pub double_px: f32,
}

impl Default for GridSpec {
    fn default() -> Self {
        Self { base_px: 4.0, double_px: 8.0 }
    }
}

/// Classe di manopola per la gerarchia dimensionale Analog Industrial.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnobClass {
    /// Manopola primaria (Input, Output, Threshold, Ratio...): 68-84 px.
    Primary,
    /// Manopola secondaria (EQ gain, Q, trim...): 52-62 px.
    Secondary,
}

/// Livello tipografico MinimalStudio.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypoLevel {
    Display,
    Heading,
    Body,
    Caption,
}

/// Errore di violazione di una grammatica di design.
#[derive(Debug, Clone, PartialEq)]
pub enum GrammarError {
    KnobSizeOutOfRange {
        class: KnobClass,
        diameter_px: f32,
        min_px: f32,
        max_px: f32,
    },
    FittsLawViolation { diameter_px: f32, min_px: f32 },
    RackScrewMarginViolation { margin_px: f32, expected_px: f32 },
}

/// Grammatica *Analog Industrial*: griglia 4/8 px, margine viti rack 36 px,
/// gerarchia manopole primarie (68-84 px) vs secondarie (52-62 px),
/// legge di Fitts (>= 44 px primari), allineamento ottico assi, luce 120°.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnalogIndustrial {
    pub grid: GridSpec,
    pub rack_screw_margin_px: f32,
    pub knob_primary_px: (f32, f32),
    pub knob_secondary_px: (f32, f32),
    pub fitts_min_primary_px: f32,
    pub light_angle_deg: f32,
}

impl Default for AnalogIndustrial {
    fn default() -> Self {
        Self {
            grid: GridSpec::default(),
            rack_screw_margin_px: 36.0,
            knob_primary_px: (68.0, 84.0),
            knob_secondary_px: (52.0, 62.0),
            fitts_min_primary_px: 44.0,
            light_angle_deg: 120.0,
        }
    }
}

impl AnalogIndustrial {
    /// Verifica che il diametro della manopola rispetti la gerarchia
    /// dimensionale dichiarata.
    pub fn validate_knob(&self, class: KnobClass, diameter_px: f32) -> Result<(), GrammarError> {
        let (min_px, max_px) = match class {
            KnobClass::Primary => self.knob_primary_px,
            KnobClass::Secondary => self.knob_secondary_px,
        };
        if !diameter_px.is_finite() || diameter_px < min_px || diameter_px > max_px {
            return Err(GrammarError::KnobSizeOutOfRange {
                class,
                diameter_px,
                min_px,
                max_px,
            });
        }
        Ok(())
    }

    /// Verifica la legge di Fitts: i controlli primari devono misurare >= 44 px.
    pub fn fitts_ok(&self, diameter_px: f32) -> bool {
        diameter_px.is_finite() && diameter_px >= self.fitts_min_primary_px
    }

    /// Verifica che il margine laterale delle viti rack sia pari a 36 px.
    pub fn validate_rack_margin(&self, margin_px: f32) -> Result<(), GrammarError> {
        if (margin_px - self.rack_screw_margin_px).abs() > f32::EPSILON * 4.0 {
            return Err(GrammarError::RackScrewMarginViolation {
                margin_px,
                expected_px: self.rack_screw_margin_px,
            });
        }
        Ok(())
    }

    pub const fn light_angle(&self) -> f32 {
        self.light_angle_deg
    }
}


/// Grammatica *Wa / Wabi-Sabi*: spazio negativo *Ma (間)* (45%..60% area libera
/// su Washi/Sumi-e), asimmetria *Fukinsei*, accento Rosso Mattone *Urushi*
/// (`#C8523B`, <= 5% area), zero cornici chiuse (solo angoli `⌜` `⌟`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WaWabiSabi {
    pub ma_free_area_ratio: (f32, f32),
    pub fukinsei: bool,
    pub urushi_red: [u8; 3],
    pub urushi_max_area_ratio: f32,
    pub closed_frames_forbidden: bool,
}

impl Default for WaWabiSabi {
    fn default() -> Self {
        Self {
            ma_free_area_ratio: (0.45, 0.60),
            fukinsei: true,
            urushi_red: [0xC8, 0x52, 0x3B],
            urushi_max_area_ratio: 0.05,
            closed_frames_forbidden: true,
        }
    }
}

impl WaWabiSabi {
    /// Verifica che il rapporto tra area libera e area totale rispetti *Ma*.
    pub fn ma_ratio_ok(&self, free_area_ratio: f32) -> bool {
        free_area_ratio.is_finite()
            && free_area_ratio >= self.ma_free_area_ratio.0
            && free_area_ratio <= self.ma_free_area_ratio.1
    }

    /// Verifica che l'area dell'accento *Urushi* non superi il 5% della superficie.
    pub fn urushi_area_ok(&self, urushi_area_ratio: f32) -> bool {
        urushi_area_ratio.is_finite()
            && urushi_area_ratio >= 0.0
            && urushi_area_ratio <= self.urushi_max_area_ratio
    }

    /// Colore Rosso Mattone *Urushi* (`#C8523B`).
    pub const fn urushi_red(&self) -> [u8; 3] {
        self.urushi_red
    }
}

/// Grammatica *MinimalStudio*: gerarchia tipografica a 4 livelli, cifre
/// tabulari monospace, contrasto riposante.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MinimalStudio {
    pub tabular_monospace_digits: bool,
    pub levels: [TypoLevel; 4],
}

impl Default for MinimalStudio {
    fn default() -> Self {
        Self {
            tabular_monospace_digits: true,
            levels: [
                TypoLevel::Display,
                TypoLevel::Heading,
                TypoLevel::Body,
                TypoLevel::Caption,
            ],
        }
    }
}

impl MinimalStudio {
    pub const fn level_count(&self) -> usize {
        self.levels.len()
    }
}

/// Le tre grammatiche di design supportate dalla libreria.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DesignGrammar {
    AnalogIndustrial(AnalogIndustrial),
    WaWabiSabi(WaWabiSabi),
    MinimalStudio(MinimalStudio),
}

impl DesignGrammar {
    pub const fn grammar_name(&self) -> &'static str {
        match self {
            DesignGrammar::AnalogIndustrial(_) => "AnalogIndustrial",
            DesignGrammar::WaWabiSabi(_) => "WaWabiSabi",
            DesignGrammar::MinimalStudio(_) => "MinimalStudio",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn analog_industrial_default_values() {
        let grammar = AnalogIndustrial::default();
        assert!((grammar.rack_screw_margin_px - 36.0).abs() < f32::EPSILON);
        assert_eq!(grammar.knob_primary_px, (68.0, 84.0));
        assert_eq!(grammar.knob_secondary_px, (52.0, 62.0));
        assert!((grammar.fitts_min_primary_px - 44.0).abs() < f32::EPSILON);
        assert!((grammar.light_angle() - 120.0).abs() < f32::EPSILON);
        assert_eq!(grammar.grid.base_px, 4.0);
        assert_eq!(grammar.grid.double_px, 8.0);
    }

    #[test]
    fn analog_industrial_knob_hierarchy() {
        let grammar = AnalogIndustrial::default();
        // Manopole primarie valide: 68-84 px.
        assert!(grammar.validate_knob(KnobClass::Primary, 68.0).is_ok());
        assert!(grammar.validate_knob(KnobClass::Primary, 84.0).is_ok());
        assert!(grammar.validate_knob(KnobClass::Primary, 76.0).is_ok());
        // Fuori gerarchia.
        assert!(matches!(
            grammar.validate_knob(KnobClass::Primary, 60.0),
            Err(GrammarError::KnobSizeOutOfRange { .. })
        ));
        assert!(matches!(
            grammar.validate_knob(KnobClass::Primary, 90.0),
            Err(GrammarError::KnobSizeOutOfRange { .. })
        ));
        // Manopole secondarie valide: 52-62 px.
        assert!(grammar.validate_knob(KnobClass::Secondary, 52.0).is_ok());
        assert!(grammar.validate_knob(KnobClass::Secondary, 62.0).is_ok());
        assert!(matches!(
            grammar.validate_knob(KnobClass::Secondary, 48.0),
            Err(GrammarError::KnobSizeOutOfRange { .. })
        ));
        assert!(matches!(
            grammar.validate_knob(KnobClass::Secondary, 63.0),
            Err(GrammarError::KnobSizeOutOfRange { .. })
        ));
        // NaN rifiutato.
        assert!(grammar
            .validate_knob(KnobClass::Primary, f32::NAN)
            .is_err());
    }

    #[test]
    fn analog_industrial_fitts_and_margin() {
        let grammar = AnalogIndustrial::default();
        assert!(grammar.fitts_ok(44.0));
        assert!(grammar.fitts_ok(68.0));
        assert!(!grammar.fitts_ok(30.0));
        assert!(!grammar.fitts_ok(f32::NAN));
        assert!(grammar.validate_rack_margin(36.0).is_ok());
        assert!(matches!(
            grammar.validate_rack_margin(28.0),
            Err(GrammarError::RackScrewMarginViolation { .. })
        ));
        assert!(grammar.validate_rack_margin(36.0 + f32::EPSILON * 2.0).is_ok());
    }

    #[test]
    fn wa_wabi_sabi_ma_space() {
        let wa = WaWabiSabi::default();
        assert!(wa.ma_ratio_ok(0.45));
        assert!(wa.ma_ratio_ok(0.50));
        assert!(wa.ma_ratio_ok(0.60));
        assert!(!wa.ma_ratio_ok(0.44));
        assert!(!wa.ma_ratio_ok(0.62));
        assert!(!wa.ma_ratio_ok(f32::NAN));
        assert!(wa.fukinsei);
        assert!(wa.closed_frames_forbidden);
    }

    #[test]
    fn wa_wabi_sabi_urushi() {
        let wa = WaWabiSabi::default();
        assert_eq!(wa.urushi_red(), [0xC8, 0x52, 0x3B]);
        assert!(wa.urushi_area_ok(0.0));
        assert!(wa.urushi_area_ok(0.03));
        assert!(wa.urushi_area_ok(0.05));
        assert!(!wa.urushi_area_ok(0.05001));
        assert!(!wa.urushi_area_ok(0.08));
        assert!(!wa.urushi_area_ok(-0.01));
    }

    #[test]
    fn minimal_studio_levels() {
        let studio = MinimalStudio::default();
        assert!(studio.tabular_monospace_digits);
        assert_eq!(studio.level_count(), 4);
        assert!(matches!(
            studio.levels[0],
            TypoLevel::Display
        ));
        assert!(matches!(studio.levels[3], TypoLevel::Caption));
    }

    #[test]
    fn design_grammar_names() {
        assert_eq!(
            DesignGrammar::AnalogIndustrial(AnalogIndustrial::default()).grammar_name(),
            "AnalogIndustrial"
        );
        assert_eq!(
            DesignGrammar::WaWabiSabi(WaWabiSabi::default()).grammar_name(),
            "WaWabiSabi"
        );
        assert_eq!(
            DesignGrammar::MinimalStudio(MinimalStudio::default()).grammar_name(),
            "MinimalStudio"
        );
    }
}

