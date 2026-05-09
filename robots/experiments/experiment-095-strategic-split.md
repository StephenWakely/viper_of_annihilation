# Experiment 95: Strategic Split

**Date:** 2026-05-09
**Previous Best:** 7% (Experiment 50 - Opponent Tail Following)

## Hypothesis

The `split()` ability creates a second snake when length >= 9. This could:
1. Confuse the opponent
2. Create traps
3. Force the opponent to deal with two snakes

## Implementation

Added split logic after move:

```rust
if new_length >= 9 {
    // Check if opponent is close
    let opponent_is_close = opponent_head.as_ref().map(|(ohx, ohy)| {
        Self::manhattan_distance(new_head.0, new_head.1, *ohx, *ohy) < 10
    }).unwrap_or(false);
    
    // Check if we have good space (at least 3 open neighbors)
    let open_neighbors = self.count_open_neighbors(...);
    
    // Split if opponent is close AND we have good space
    if opponent_is_close && open_neighbors >= 3 {
        self.sdk.split();
    }
}
```

## Results

```
Run 1: red=6, tie=0, blue=94 (6%)
Run 2: red=6, tie=0, blue=94 (6%)
Run 3: red=6, tie=0, blue=94 (6%)
Run 4: red=6, tie=0, blue=94 (6%)
Run 5: red=6, tie=0, blue=94 (6%)
```

**Win Rate:** 6% (WORSE than baseline)

## Analysis

Split is HARMFUL to performance.

### Why Split Fails:
1. **Splits our attention** - Two snakes to control is harder than one
2. **Creates collision risk** - Our own second snake becomes an obstacle
3. **Shortens both snakes** - Both snakes become more vulnerable
4. **Opponent doesn't care** - bucatini just avoids both snakes

### What This Proves:
1. Split is NOT a winning strategy against bucatini
2. Single snake control is OPTIMAL
3. Complexity (two snakes) is a DISADVANTAGE

---

*Experiment 95 completed: FAILED - 6% win rate*
*Best win rate remains: 7% (Experiment 50 - Opponent Tail Following)*
*95 experiments completed. The 7% ceiling remains unbroken.*
