# Experiment 48: Tail Position Prediction

## Date: 2026-05-09

## Hypothesis

**Fundamental insight:** The current code treats ALL body segments (including the tail) as static obstacles. But the tail MOVES every tick!

**Key observation:** 
- When a snake moves, the tail vacates its current position
- A cell that is currently the tail will be EMPTY next tick (unless the snake ate food)
- This means we could potentially move through where the tail WILL BE

**Strategy:**
1. Track our tail position accurately
2. Track opponent's tail position (via observation)
3. Allow moves into cells that are currently the tail (it will move away)
4. Allow moves into cells that will be the opponent's tail position

**Why this is different from everything tried before:**
- Previous experiments treated body as static obstacles
- This exploits the DYNAMIC nature of the tail
- This is a fundamental mechanic exploitation, not a heuristic tweak
- This could open up escape routes that appear blocked

## Why This Might Work

1. **Escape tight spaces:** What appears trapped might not be - the tail moves!
2. **Follow opponent's tail:** We can safely follow where their tail was
3. **Better space utilization:** We're not unnecessarily avoiding tail positions
4. **Novel approach:** Nothing like this has been tried in 47 previous experiments

## Implementation

```rust
// Track tail positions
struct TailTracker {
    our_tail: Option<(u32, u32)>,
    our_prev_tail: Option<(u32, u32)>,
    opponent_tail: Option<(u32, u32)>,
    opponent_prev_tail: Option<(u32, u32)>,
}

// Update after each move
fn update_tail_tracker(&mut self, new_length: u32) {
    // If we didn't grow, tail moved from old position
    // If we grew, tail stayed at old position
}

// In move scoring, allow moves into:
// - Our current tail position (it will move away)
// - Opponent's current tail position (it will move away)
```

## Risk

- Logic bugs in tail tracking could cause self-collision
- Opponent tail tracking requires observation (CPU cost)
- Might not help if bucatini also uses this technique

## Success Criteria

- Win rate > 6%
- Fewer deaths from "trapped" situations
- No self-collision bugs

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
