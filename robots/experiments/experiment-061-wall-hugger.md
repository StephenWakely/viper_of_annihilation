# Experiment 61: Wall Hugger Strategy

**Date:** 2026-05-09
**Hypothesis:** Actively hugging walls will provide defensive advantage and force bucatini into vulnerable open-space positions.

## Theory

By staying close to walls:
1. **Reduced exposure**: Wall protects from one direction
2. **Predictable patterns**: Easier for us to navigate, harder for opponent to predict
3. **Force opponent out**: We take "safe" wall space, forcing bucatini into dangerous center
4. **Corner trapping**: Eventually push opponent toward corners

## Implementation

Add wall-hugging bonus to move scoring:
- Bonus for being within 3 cells of any wall
- Stronger bonus for being within 1-2 cells
- Only activates when wall distance is small
- Does NOT override safety (still avoid walls)

## Scoring Addition

```rust
// Wall hugger bonus
let wall_bonus = if min_wall_dist <= 3 {
    (4 - min_wall_dist) * 30  // Max 90 bonus at wall
} else {
    0
};
score += wall_bonus;
```

## Expected Outcome

- Win rate: 7% → 9-10%
- Survival: Similar or better
- Bucatini forced into center, more likely to make mistakes

## Risk Assessment

**Medium risk**: Could starve if too defensive, but core food-seeking remains.

## Test Plan

1. Build WASM
2. Run 100 games vs bucatini_v3
3. Record: red/tie/blue/win_rate
4. Compare to 7% baseline
