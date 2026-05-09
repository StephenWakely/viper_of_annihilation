# Experiment 67: Head-to-Head Aggression

**Date:** 2026-05-09
**Hypothesis:** When we're longer than opponent, we should NOT avoid head-to-head collisions - we should WIN them.

## Theory

Current behavior:
- Heavy penalty (-200) for opponent head
- Always avoid head-to-head
- Bucatini likely exploits this by forcing collisions

NEW APPROACH:
1. **When longer than opponent**: Reduce head penalty,甚至 add bonus
2. **When shorter**: Keep heavy penalty (avoid death)
3. **When equal**: Standard penalty

Key insight: Head-to-head collisions aren't 50/50 - the LONGER snake wins because:
- Longer snake has more momentum (metaphorically)
- Longer snake can afford to risk collision more
- Shorter snake should yield to avoid death

## Implementation

Dynamic head penalty:
```rust
if our_length > opponent_length {
    // We're longer - be aggressive, reduce penalty
    score -= 50;  // Much lighter penalty
} else {
    // We're shorter or equal - avoid head-to-head
    score -= 200;  // Heavy penalty
}
```

## Expected Outcome

- Win rate: 7% → 10-12%
- We win head-to-head when longer
- Opponent makes mistakes when we're aggressive

## Risk Assessment

**High risk**: Wrong length estimation could cause fatal collisions.

## Test Plan

1. Build WASM
2. Run 100 games vs bucatini_v3
3. Record: red/tie/blue/win_rate
4. Compare to 7% baseline
