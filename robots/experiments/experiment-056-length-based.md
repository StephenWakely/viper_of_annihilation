# Experiment 56: Length-Based Strategy

**Date:** 2026-05-09
**Experiment Number:** 56

## Hypothesis

Adapting behavior based on OUR length (not opponent's) would improve win rate:
- Short snake (< 10): Ultra-aggressive food seeking
- Medium snake (10-20): Balanced
- Long snake (> 20): Ultra-defensive space prioritization

## Implementation

Length-based weight adjustments:

```rust
let (food_weight, space_weight, wall_weight) = if our_length < 10 {
    (90, 60, 40)  // Aggressive
} else if our_length < 20 {
    (60, 100, 50) // Balanced
} else {
    (40, 150, 60) // Defensive
};
```

## Results

| Run | Red Wins | Ties | Blue Wins | Win Rate |
|-----|----------|------|-----------|----------|
| 1   | 5        | 0    | 95        | 5%       |
| 2   | 5        | 0    | 95        | 5%       |
| 3   | 5        | 0    | 95        | 5%       |

**Average Win Rate: 5%** (vs 7% baseline)

## Analysis

**FAILED** - Win rate dropped from 7% to 5%.

### Root Causes

1. **Length-based weight changes disrupted baseline balance** - The 6% baseline weights were carefully tuned
2. **Aggressive early play caused more deaths** - Higher food priority led to riskier moves
3. **Defensive late play came too late** - By the time we're long, games are often already decided
4. **Length thresholds may be wrong** - 10/20 may not match optimal strategy transitions

### Key Lesson

Length-based adaptation is similar to tick-based adaptation (Ex 52) - both disrupt the balanced baseline. The baseline weights work well regardless of length.

## Conclusion

Length-based strategy FAILED. Similar to Experiment 52's failure.

**Decision:** Revert to baseline (Experiment 50).

---
*Experiment 56 - Failed*
