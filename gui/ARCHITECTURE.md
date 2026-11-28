# Architecture — greg_gui_core

## Components
- Widget library: RotaryKnob, DropdownSelect, PillButton, Meter (IN/OUT/GR).
- VStack 3-layer layout per knob/slider (label, control, formatted value).
- Atomic telemetry (AtomicU32/AtomicBool, Ordering::Relaxed) from audio `process()`.
- Build context: `EditorData.build(cx)` wrapped in `std::panic::catch_unwind`.

## Layout System
- External JSON `gui_layout.json` with absolute coordinates; automatic fallback to procedural grid if invalid/missing.
- Knob sizes: Large=64px (hero controls), Medium=48px (secondary dynamics), Small=36px (future refinement, unused now).
- Bipolar arcs centered at hour 12 for unipolar/rotary controls.
- Right-click menu: assign CLAP param, change style, duplicate/delete, color picker.

## Interaction
- All controls active, reactive, bidirectional sync with host params (`nih-plug`).
- Telemetry 60 FPS via Relaxed atomics only.
- Zero text overlap: label top, control center, bottom value (max 1–2 decimals).

## Security
- Model registration before instantiating widgets.
- No zero-crash UI thread.