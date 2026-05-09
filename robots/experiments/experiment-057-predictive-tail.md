# Experiment 57: Predictive Tail Following

**Date:** 2026-05-09
**Experiment Number:** 57

## Hypothesis

Predicting where the opponent's tail will be next tick (based on their movement direction) and following that position would be more effective than following the current tail position.

## Implementation

Track previous opponent head and predict tail movement:

```rust
// Calculate opponent's movement
let move_dx = *ox as i32 - *px as i32;
let move_dy = *oy as i32 - *py as i32;

// Predict tail moves in same direction
let pred_tx = (*tx as i32 + move_dx).clamp(...);
let pred_ty = (*ty as i32 + move_dy).clamp(...);

// Follow predicted position
if dist_to_pred_tail < 15 {
    score += (15 - dist) * 5;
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

1. **Prediction was inaccurate** - Opponent may eat food, causing tail to stay in place instead of moving
2. **Added complexity without benefit** - Tracking previous head and predicting added code without improvement
3. **Simple current-tail following (Ex 50) was better** - The baseline approach was more robust

### Key Lesson

Simplicity wins. The baseline's simple "follow current tail" approach is more reliable than prediction, which can be wrong when opponent eats.

## Conclusion

Predictive tail following FAILED. The baseline's simplicity is superior.

**Decision:** Revert to baseline (Experiment 50).

---
*Experiment 57 - Failed*
