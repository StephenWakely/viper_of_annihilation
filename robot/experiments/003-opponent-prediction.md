# Experiment 003: Opponent Movement Prediction

**Date:** 2026-05-08  
**Goal:** Increase win rate from 6% by predicting opponent movement  
**Hypothesis:** Bucatini moves deterministically. If we predict their next 1-2 positions, we can yield before head-to-head collisions.

## Strategy

1. Track opponent head position for last 3 ticks
2. Extrapolate their direction
3. Predict next 1-2 positions
4. Add heavy penalty for moves that would collide with predicted positions
5. Yield to opponent when collision is predicted

## Implementation

### Data Structure
```rust
struct OpponentTracker {
    history: [(u32, u32); 3],  // Last 3 positions
    count: usize,
}
```

### Prediction Logic
```rust
// Calculate direction from last 2 positions
let dir = predict_direction(history[1], history[0]);

// Predict next position
let predicted = apply_direction(current, dir);

// Add collision penalty
if would_collide(our_next, predicted) {
    score -= 2000;
}
```

### Alternative: Cut Off Opponent
Also tried cutting off opponent by moving between them and food:
```rust
// If opponent is closer to food, try to cut them off
if opp_food_dist < our_food_dist && opp_food_dist <= 15 {
    // Bonus for moving to position between opponent and food
    let mid_x = (ohx + *fx) / 2;
    let mid_y = (ohy + *fy) / 2;
    score -= dist_to_mid * 40;
}
```

## Expected Outcome

- Win rate: 10-15%
- Head-to-head collisions: Should drop significantly
- We yield when opponent has right of way

## Results

**Build:** ✅ Success  
**Benchmark:** 100 games vs bucatini_v3

```
red: 6
tie: 0
blue: 94
win_rate: 6%
```

## Decision

[X] Revert - Win rate unchanged (6% -> 6%)

## Analysis

Opponent movement prediction did NOT improve win rate. Possible reasons:

1. **Bucatini is unpredictable** - They change direction frequently
2. **Prediction too late** - By the time we predict, it's too late to yield
3. **Wrong problem** - Head-to-head isn't the main cause of losses
4. **Cut-off backfires** - Trying to cut off opponent makes us vulnerable to walls

## Lessons Learned

- Simple direction prediction doesn't work against smart opponents
- Bucatini likely has better prediction than we do
- Need to understand opponent's actual strategy first
- Cutting off opponent is risky - may cause wall collisions

## Next Steps

Try different strategies:
1. Tail following - follow our own tail to create safe space
2. Adaptive strategy - play differently when winning vs losing
3. Corridor detection - avoid getting trapped in narrow spaces
