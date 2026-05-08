# Experiment 001: Opponent Head Chasing

**Date:** 2026-05-08  
**Goal:** Increase win rate from 6% by actively trapping bucatini  
**Hypothesis:** Aggressively chasing opponent head will force them into corners/walls

## Strategy

Instead of just avoiding the opponent head, we will:
1. Track opponent head position
2. When opponent is within 10 cells, prioritize moves that reduce distance to opponent head
3. Force opponent toward walls and corners
4. Create head-to-head situations where we have the advantage (we're longer)

## Implementation

Changes to `score_move()`:
- Add opponent head distance bonus (negative = closer is better)
- Only activate when opponent is within 10 cells
- Weight: -100 (strong attraction when close)

## Code Changes

```rust
// In score_move, after food attraction:
if let Some((ohx, ohy)) = opponent_head {
    let opp_dist = manhattan_distance(nx, ny, *ohx, *ohy);
    if opp_dist <= 10 {
        score -= opp_dist as i32 * 100; // Aggressive chase!
    }
}
```

## Expected Outcome

- Win rate: 8-12%
- Head-to-head collisions: May increase but we should win more
- Opponent forced into walls more often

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

Opponent head chasing did NOT improve win rate. Possible reasons:

1. **Bucatini handles head-to-head well** - They may have better prediction
2. **Chasing causes unsafe moves** - We sacrifice wall safety to chase
3. **Wrong target** - Should focus on cutting off opponent, not chasing head

## Lessons Learned

- Simple chasing is too naive against a competent opponent
- Need to predict opponent movement, not just react to current position
- Wall safety must always be maintained - can't sacrifice it for chasing

## Next Steps

Try different strategies:
1. Opponent head prediction (where will they be in 2 ticks?)
2. Cut off opponent escape routes
3. Be more defensive - let bucatini make mistakes
