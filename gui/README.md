# GUI_SPEC — Standalone 2D Vizia Designer (crates/greg_gui_core)

## Overview
Standalone GUI designer for Analog-Vibe plugins, built on Rust + Vizia hardware-style UI.
Integrates parameter handling via CLAP host (`param_id`), supports dropdowns, rotary knobs, pill buttons.
External layout JSON (`gui_layout.json`) with absolute coordinates.

## Tech Stack
- Rust `f64`, `#![forbid(unsafe_code)]`
- Vizia 2D widget library
- crates/greg_gui_core (v2)
- Zero allocations in UI thread, telemetry lock-free AtomicU32.

## Role
Defines grid, knob sizes (Large/Medium/Small), control cells, menus, interactive curves.
Manipulates parameters bidirectionally with host (`nih-plug`).

## Safety
- Model registration before widgets.
- Closure wrapped in `std::panic::catch_unwind`.
- No zero-crash UI thread.