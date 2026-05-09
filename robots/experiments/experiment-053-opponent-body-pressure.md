# Experiment 53: Opponent Body Pressure (Herding)

**Date:** 2026-05-09
**Experiment Number:** 53

## Hypothesis

Pressuring toward the opponent's nearest body segment (instead of just following the tail) would actively guide them into worse positions and improve win rate.

## Implementation

Added tracking of opponent's nearest body segment and pressure bonus:

```rust
// Track nearest body segment
if opponent_nearest_body.is_none() || dist < current_nearest_dist {
    opponent_nearest_body = Some((nx, ny));
}

// Pressure bonus
if dist_to_body < 12 {
    let pressure = (12 - dist_to_body) as i32 * 8;
    score += pressure;
}
```

## Results

| Run | Red Wins | Ties | Blue Wins | Win Rate |
|-----|----------|------|-----------|----------|
| 1   | 7        | 0    | 93        | 7%       |
| 2   | 7        | 0    | 93        | 7%       |
| 3   | 7        | 0    | 93        | 7%       |

**Average Win Rate: 7%** (vs 7% baseline)

## Analysis

**NO IMPROVEMENT** - Win rate remained at 7%.

### Key Findings

1. **Herding pressure didn't provide additional benefit** - The baseline tail following already provides optimal engagement
2. **Nearest body tracking was accurate** - But didn't translate to better positioning
3. **Bucatini handles pressure well** - Doesn't get forced into bad positions

### What Worked

- Tracking nearest body segment was reliable
- Pressure bonus didn't break the baseline

### What Didn't Work

- Pressure toward body didn't force opponent into worse positions
- Combined with tail following, no synergistic effect

## Conclusion

Herding strategy provided no improvement over baseline. The 7% ceiling remains.

**Decision:** Revert to baseline (Experiment 50).

---
*Experiment 53 - No Improvement*
