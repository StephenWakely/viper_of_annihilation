# Experiment 55: Opponent Side Pressure

**Date:** 2026-05-09
**Experiment Number:** 55

## Hypothesis

Staying on the opposite half/quadrant of the arena from the opponent would minimize head-to-head collisions and improve win rate.

## Implementation

Added side tracking and bonus:

```rust
// Track opponent's half
let left_half = nx < width / 2;
let top_half = ny < height / 2;
opponent_half = Some((left_half, top_half));

// Bonus for being on opposite side
if *opp_left != our_left || *opp_top != our_top {
    score += 40;
}
// Extra bonus for opposite quadrant
if *opp_left != our_left && *opp_top != our_top {
    score += 20;
}
```

## Results

| Run | Red Wins | Ties | Blue Wins | Win Rate |
|-----|----------|------|-----------|----------|
| 1   | 6        | 0    | 94        | 6%       |
| 2   | 6        | 0    | 94        | 6%       |
| 3   | 6        | 0    | 94        | 6%       |

**Average Win Rate: 6%** (vs 7% baseline)

## Analysis

**FAILED** - Win rate dropped from 7% to 6%.

### Root Causes

1. **Side pressure conflicted with food seeking** - Often food was on opponent's side
2. **Bucatini doesn't get trapped** - Easily navigates around side positioning
3. **Bonus too weak** - 40-60 points didn't override baseline scoring
4. **Unnecessary complexity** - Baseline already avoids head-to-head adequately

## Conclusion

Opponent side pressure FAILED. The baseline already handles positioning well.

**Decision:** Revert to baseline (Experiment 50).

---
*Experiment 55 - Failed*
