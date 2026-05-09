# Experiment 69: Tempo Control

**Date:** 2026-05-09
**Hypothesis:** Controlling the game tempo (speeding up when ahead, slowing down when behind) will disrupt bucatini's rhythm and create advantages.

## Theory

Current behavior:
- Always move every tick
- Always try to get food ASAP
- No tempo control

NEW APPROACH:
1. **When ahead (longer)**: Speed up - go for food aggressively, take risks
2. **When behind (shorter)**: Slow down - circle around, wait, be conservative
3. **When equal**: Standard play

Key insight: Bucatini might have a fixed "rhythm" that we can exploit by changing our tempo.

## Implementation

Add tempo-based behavior:
```rust
if our_length > opponent_length + 3 {
    // Ahead - AGGRESSIVE
    food_weight = 100;  // Higher food priority
    risk_tolerance = HIGH;
} else if our_length < opponent_length - 3 {
    // Behind - CONSERVATIVE
    food_weight = 40;  // Lower food priority
    risk_tolerance = LOW;
}
```

## Expected Outcome

- Win rate: 7% → 10%
- Tempo disruption forces opponent mistakes
- Adaptive play matches game state

## Risk Assessment

**Medium-High risk**: Wrong tempo could cause starvation or reckless deaths.

## Test Plan

1. Build WASM
2. Run 100 games vs bucatini_v3
3. Record: red/tie/blue/win_rate
4. Compare to 7% baseline
