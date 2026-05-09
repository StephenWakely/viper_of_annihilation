# Experiment 58: Distance Keeper

**Date:** 2026-05-09
**Experiment Number:** 58

## Hypothesis

Adding distance awareness to complement tail following - penalizing moves that get us too close to the opponent - would improve win rate by maintaining safer engagement distance.

## Implementation

Distance-based penalties and bonuses:

```rust
if let Some((ohx, ohy)) = opponent_head {
    let current_dist = manhattan_distance(x, y, ohx, ohy);
    let next_dist = manhattan_distance(nx, ny, ohx, ohy);
    
    // Penalize getting closer when already close
    if current_dist < 8 && next_dist < current_dist {
        score -= current_dist * 10;
    }
    
    // Bonus for maintaining/increasing distance
    if current_dist < 8 && next_dist >= current_dist {
        score += 30;
    }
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

1. **Distance penalties conflicted with tail following bonus** - The two strategies worked against each other
2. **Combined logic created suboptimal decisions** - Sometimes we wanted to get close (tail following), sometimes stay away (distance keeper)
3. **Baseline already handles distance adequately** - The tail following approach naturally maintains good distance

### Key Lesson

Adding complementary strategies can create conflicts. The baseline's simple tail following already handles distance well without needing explicit distance management.

## Conclusion

Distance keeper FAILED. The baseline is already optimal.

**Decision:** Revert to baseline (Experiment 50).

---
*Experiment 58 - Failed*
