# ZDF Filters Review

## Module: `zdf_filters.rs`

### Bug 1 – ZdfSvf.process (lines 145‑156)
**Classification:** [ROSSO]  
**Issue:** The Newton‑Raphson loop attempts to solve for `v3` instead of the saturated state `v1`. The update uses an incorrect intermediate `ic1eq_new = v3 + v3 - self.ic1eq`, which does not represent the actual implicit equation. Consequently the saturation behavior is wrong, the algorithm may diverge, and the filter can produce NaN/Inf or unstable output.  

### Bug 2 – TiltEq.process (lines 210‑214)
**Classification:** [ROSSO]  
**Issue:** The output gain is computed as `((1‑tilt)*0.5)*lp + ((1+tilt)*0.5)*hp`. This halves the total gain, causing a –6 dB offset at DC and a deep –∞ dB notch at the pivot frequency when `tilt = 0`. A tilt EQ must preserve unity gain at the pivot and flat response elsewhere; the current implementation violates this requirement.

### Other observations
- The rest of the file (IirCascade, CombFilter, NaturalPhaseEq) follows correct mathematical derivations and respects the `forbid(unsafe_code)` rule. No heap allocations, no panics, and all outputs are sanitized (`NaN`/`Inf → 0.0`).

## Final State
- **Stato Attuale del Modulo:** `ROSSO` – **BLOCCATO** (non può essere testato in DAW finché non vengono risolti i bug sopra).

## Cline Prompt (copy‑paste)
```
Fix ZdfSvf process Newton‑Raphson implementation (replace the 2‑iteration loop with a correct implicit solve for the saturated state) and correct TiltEq gain calculation (remove the 0.5 factor and use complementary LP/HP or a proper shelving formulation).
```
