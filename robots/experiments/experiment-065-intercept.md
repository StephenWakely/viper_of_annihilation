# Experiment 65: Intercept Mode - Block Opponent from Food

**Date:** 2026-05-09
**Hypothesis:** Positioning ourselves BETWEEN opponent and food will force them into suboptimal paths, giving us advantage.

## Theory

Previous food denial (Ex 38) failed because:
- We blocked ourselves too
- Bucatini found alternative food easily
- No engagement component

NEW APPROACH:
1. **Track opponent heading** - where are they moving?
2. **Track food position** - where is nearest food?
3. **Intercept position** - move between opponent and food
4. **Combine with tail-following** - stay engaged while intercepting

Key insight: We don't need to BLOCK completely, just make their path LONGER.

## Implementation

Add intercept scoring:
```rust
// If opponent is heading toward food
if opponent_heading_toward_food {
    // Bonus for being closer to food than opponent
    let our_dist = distance_to_food(head);
    let their_dist = distance_to_food(opponent_head);
    if our_dist < their_dist {
        score += 100;  // Intercept bonus
    }
}
```

## Expected Outcome

- Win rate: 7% → 10%
- Opponent forced to take longer paths
- We get more food, grow faster

## Risk Assessment

**Medium-High risk**: Intercepting might put us in danger, but tail-following provides safety.

## Test Plan

1. Build WASM
2. Run 100 games vs bucatini_v3
3. Record: red/tie/blue/win_rate
4. Compare to 7% baseline
