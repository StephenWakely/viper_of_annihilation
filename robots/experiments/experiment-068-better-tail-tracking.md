# Experiment 68: Better Tail Tracking

**Date:** 2026-05-09
**Hypothesis:** The current tail tracking is incomplete - we only see body segments near our head. A more comprehensive scan will give better tail estimates.

## Theory

Current implementation:
- Only tracks opponent body in 4 adjacent cells
- Misses body segments farther away
- Tail estimate might be wrong (not the actual tail)

NEW APPROACH:
1. **Dedicated opponent scan** - scan larger radius for ALL opponent body segments
2. **Find true tail** - segment FARTHEST from head is the tail
3. **Use better tail** - more accurate tail-following bonus

Key insight: The tail-following bonus only works if we're tracking the ACTUAL tail, not just any body segment.

## Implementation

Add opponent body scan:
```rust
// Scan larger area for opponent body
let mut all_opponent_segments = Vec::new();
for y in 0..height {
    for x in 0..width {
        let obs = self.sdk.observe(x, y);
        if matches!(obs.item, Some(ObservationItem::SnakeBody(info)) if info.snake_id != our_id) {
            all_opponent_segments.push((x, y));
        }
    }
}

// Find tail (furthest from head)
let tail = all_opponent_segments.iter()
    .max_by_key(|(tx, ty)| manhattan_distance(ohx, ohy, *tx, *ty))
    .copied();
```

## Expected Outcome

- Win rate: 7% → 9-10%
- Better tail tracking = better following
- More accurate engagement

## Risk Assessment

**Medium risk**: More observe calls might exceed CPU budget.

## Test Plan

1. Build WASM
2. Run 100 games vs bucatini_v3
3. Record: red/tie/blue/win_rate
4. Compare to 7% baseline
