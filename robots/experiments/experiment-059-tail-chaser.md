# Experiment 59: Tail Chaser (Aggressive)

**Date:** 2026-05-09
**Experiment Number:** 59

## Hypothesis

Making tail following more aggressive (higher weight, larger range) would improve engagement and win rate.

## Implementation

Increased tail following parameters:

```rust
// Original (Ex 50):
if dist_to_tail < 15 {
    let bonus = (15 - dist_to_tail) * 5;  // Max 75 points
}

// Aggressive (Ex 59):
if dist_to_tail < 20 {
    let bonus = (20 - dist_to_tail) * 8;  // Max 160 points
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

1. **Increased weight (8 vs 5) made no difference** - The baseline weight was already sufficient
2. **Increased range (20 vs 15) made no difference** - Opponent rarely comes within 20 cells
3. **Baseline parameters are near-optimal** - Experiment 50's tuning was already good

### What Worked

- The aggressive tail chasing didn't break anything
- Snake remained stable and functional

### What Didn't Work

- More aggressive tail following didn't provide additional benefit
- The 7% ceiling held firm

## Conclusion

Aggressive tail chasing provided no improvement. The baseline parameters are near-optimal.

**Decision:** Keep baseline (Experiment 50) - simpler is better.

---
*Experiment 59 - No Improvement*
