# ROADMAP — Ecosistema Analog-Vibe & Core-DSP
Copyright (c) 2026 Alberto Gregorio Ferraris. All rights reserved.

- **Milestone v0.9 — Bonifica Core-DSP P0/P1 & Zero-Alloc Real-Time:** Risoluzione completa dei rilievi `docs/CORE_DSP_AUDIT.md` e re-export dei 46 moduli (`core-dsp/TODO.md`).
- **Milestone v1.0 — Analog-Vibe 18/18 Rifinita & Hardware Reference:** GUI 2D completa (`crates/greg_gui_core/TODO.md`), calibrazione riferimento DAFx/Audio Precision e Orecchio Percettivo (`tools/clap-validator-host/TODO.md`), 18 plugin installati e validati `clap-signal-host` 18/18 in `~/.clap/Analog-vibe/`, test reali in REAPER (`TODO.md`).
- **Milestone v1.1 — Espansione 24/24 & Copertura Moduli Avanzati:** Implementati `greg_space` e `greg_tape` (20/20 PASS); in corso i restanti `greg_tube_drive`, `greg_resonance_killer_eq`, `greg_1073_1081_eq` e `greg_550_560_eq` (`TODO.md`).
- **Milestone v2.0 — Suite Dedicate & Infrastruttura Linux:** Sviluppo nei repository separati `Mastering-Vibe`, `Creative-Vibe`, `Amp-Vibe`, `PipeWire-Studio-Matrix`, `Live-Stage-Host`, `usb-ai-bridge` e `AI-Native-DAW`.
- **Milestone v2.1 — Runtime Agenti Docker Pool & Sandbox Hardening:** Configurazione container Docker leggeri per gli agenti (`web-research`, `rust-review`, `dsp-architect`) con limiti di risorse (`mem_limit`/`cpus`) sulla VM (~10 GB RAM / 6 core); container `agent-sandbox` read-only, network none, cap_drop ALL, no-new-privileges, tmpfs per operazioni ad alto rischio. Collegato a `infra/agents/`.
