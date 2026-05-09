# Experiment 63: Smooth Phase Transitions

**Date:** 2026-05-09
**Hypothesis:** Using SMOOTH weight transitions (not abrupt switches) between game phases will provide strategic depth without breaking the baseline.

## Theory

Experiment 36 (phase-based) FAILED because:
- Abrupt switches at tick 100/300 caused confusion
- Wrong weight values for each phase
- Strategy switching introduced instability

NEW APPROACH:
- SMOOTH transitions using interpolation
- No abrupt switches
- Gradual weight changes over 100-tick windows
- Core safety scoring ALWAYS active

## Phases

**Early (0-150 ticks):** Survival focus
- Higher wall distance weight
- Moderate food priority

**Mid (150-400 ticks):** Balanced
- Standard baseline weights
- Tail-following active

**Late (400+ ticks):** Aggressive
- Higher food priority (need to grow faster)
- Stronger tail-following (endgame engagement)

## Implementation

Use tick-based interpolation:
```rust
let phase_factor = (tick as f32 / 400.0).min(1.0);
let food_weight = 60.0 + phase_factor * 20.0;  // 60 → 80
let tail_weight = 5.0 + phase_factor * 5.0;    // 5 → 10
```

## Expected Outcome

- Win rate: 7% → 9-10%
- Smooth transitions prevent instability
- Adaptive weights match game state

## Risk Assessment

**Medium risk**: Weights might be wrong, but smooth transitions reduce risk.

## Test Plan

1. Build WASM
2. Run 100 games vs bucatini_v3
3. Record: red/tie/blue/win_rate
4. Compare to 7% baseline
