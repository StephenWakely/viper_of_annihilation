# Experiment 004: Tail Following

**Date:** 2026-05-08  
**Goal:** Increase win rate from 6% by following our own tail  
**Hypothesis:** When food is far away, following our tail creates guaranteed safe space. The tail moves forward every tick, opening new cells.

## Strategy

1. Track tail position (last body segment)
2. When food is far (>15-20 cells away), prioritize moves toward tail
3. This creates a "safe path" that follows the snake's own movement
4. Prevents self-trapping in tight spaces

## Implementation

```rust
// Get tail position
let tail_pos = body.tail();

// When food is far, attract to tail
if let Some((tx, ty)) = tail_pos {
    let food_dist = manhattan(x, y, fx, fy);
    if food_dist > 20 {
        let tail_dist = manhattan(x, y, tx, ty);
        let next_tail_dist = manhattan(nx, ny, tx, ty);
        score += (tail_dist - next_tail_dist) * 30;
    }
}
```

## Expected Outcome

- Win rate: 10-15%
- Self-collision deaths: Should drop significantly
- May starve more if food is scarce

## Results

**Build:** ✅ Success  
**Benchmark:** 100 games vs bucatini_v3

```
red: 5
tie: 0
blue: 95
win_rate: 5%
```

## Decision

[X] Revert - Win rate decreased (6% -> 5%)

## Analysis

Tail following made performance WORSE. Possible reasons:

1. **Too slow** - Following tail is slower than going directly to food
2. **Bucatini exploits** - They catch up while we're following tail
3. **Wrong assumption** - Tail following doesn't create advantage
4. **Missed food** - We pass food while following tail, giving advantage to opponent

## Lessons Learned

- Following tail is too passive against a competent opponent
- Speed matters - we need to get food faster than opponent
- Tail following may work in solo survival, not in competitive mode

## Next Steps

Try different strategies:
1. Adaptive strategy - play differently when winning vs losing
2. Corridor detection - avoid getting trapped in narrow spaces
3. More aggressive food seeking - prioritize food over safety when ahead
