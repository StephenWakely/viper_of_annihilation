# Experiment 43: Speak Function Exploration

## Date: 2026-05-09

## Hypothesis

The `speak()` function has NEVER been tested in any of the 40+ experiments. 

What if:
1. It affects opponent behavior (psychological warfare)?
2. It affects game mechanics somehow?
3. It's completely cosmetic but worth trying?

**This is a long shot, but we've exhausted everything else.**

## Implementation

Add speak() calls at strategic moments:
1. When we see opponent head nearby
2. When we're about to make a risky move
3. When we get food
4. Random messages throughout the game

Message limit: 50 chars per message, 10 messages per tick max.

## Why This Might Work

- If speak() affects opponent AI (even subtly), we might gain an edge
- If it's purely cosmetic, no harm done (should still get ~6%)
- Completely unexplored territory

## Messages to Try

1. "GET LOST!" - When opponent is close
2. "TOO SLOW!" - When we get food first
3. "NICE TRY!" - When opponent almost catches us
4. "GAME OVER!" - Aggressive taunt
5. Random messages to confuse

## Risk

- If speak() has side effects we don't know about, could break the snake
- Could be CPU expensive (but should be minimal)

## Success Criteria

- Win rate > 6% (if it affects opponent)
- Win rate ~6% (if cosmetic - at least we learn)
- No crashes or errors

---

## Results (to be filled after testing)

**Build:** `cargo build --release --target=wasm32-unknown-unknown`

**Benchmark:** `snake_runtime -r our.wasm -b bucatini_v3.wasm --json`

**Sample Size:** 100 games

**Results:**
```
red: X
tie: Y
blue: Z
win_rate: X/(X+Y+Z) = Z%
```

**Verdict:** [ ] Improvement  [ ] No Change  [ ] Regression
