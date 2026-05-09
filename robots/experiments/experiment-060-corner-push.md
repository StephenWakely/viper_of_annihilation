# Experiment 60: Corner Push Strategy

**Date:** 2026-05-09
**Experiment Number:** 60

## Hypothesis

Actively positioning to push the opponent toward corners (where they're more vulnerable) would improve win rate.

## Implementation

Corner detection and positioning logic:

```rust
// Find closest corner to opponent
let dist_to_top_left = ohx + ohy;
let dist_to_top_right = (width - 1 - ohx) + ohy;
// ... etc

// Bonus for positioning between opponent and corner
if dist_to_corner < opp_dist_to_corner && opp_dist_to_corner < 15 {
    score += 40;
}

// Bonus for being on opposite side from corner
if our_side == corner_side && opp_side != corner_side {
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

1. **Corner positioning conflicted with food seeking** - Often food was not near corners
2. **Bucatini doesn't get trapped in corners** - Easily navigates out of corner situations
3. **Bonus too weak** - 40-60 points didn't override baseline scoring
4. **Complex logic added bugs** - Corner calculation was error-prone

### Key Lesson

Corner-based strategies don't work against a skilled opponent. Bucatini handles corner situations well, and the positioning conflicts with food seeking.

## Conclusion

Corner push strategy FAILED. Position-based strategies don't provide benefit against bucatini.

**Decision:** Revert to baseline (Experiment 50).

---
*Experiment 60 - Failed*
