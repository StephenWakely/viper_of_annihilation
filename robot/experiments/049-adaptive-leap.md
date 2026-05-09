# Experiment 49: Adaptive Leap Strategy

## Date: 2026-05-09

## Hypothesis

Previous leap experiments failed because they were too aggressive or poorly timed. This experiment uses leap MORE CONSERVATIVELY and ONLY when it provides clear benefit:

**Key insights about leap:**
1. Leap consumes tail (we shrink by 1)
2. Leap leaves poison at old tail position
3. Leap can only be used once every 2 ticks
4. Must move before leaping

**Strategy:**
1. **Escape mode:** If we're getting trapped (≤2 open neighbors), leap to create space
2. **Barrier mode:** If opponent is close (<10 cells), leap to create poison barrier
3. **Never leap** when we have plenty of space and no immediate threat

**Why this might work:**
- Previous leap experiments were too aggressive
- This is OPPORTUNISTIC, not mandatory
- Leap is used as an EMERGENCY tool, not a primary strategy
- Creates poison barriers that constrain opponent

## Why This is Different

1. **Previous leap experiments:**
   - Experiment 11: Leap when 2 cells ahead of opponent (5%)
   - Experiment 25: Leap-First Strategy (0% - catastrophic)
   - Experiment 33: Strategic leap warfare (4%)

2. **Our approach:**
   - Leap ONLY when trapped or threatened
   - Never leap when safe
   - Use leap as emergency escape, not offense

## Implementation

```rust
fn should_leap(&self, x, y, open_neighbors, opponent_distance) -> bool {
    // Emergency: We're trapped
    if open_neighbors <= 2 {
        return true;
    }
    
    // Threat: Opponent is very close
    if opponent_distance < 5 {
        return true;
    }
    
    // Otherwise, don't leap
    false
}

// In game loop:
if should_leap(...) && can_leap() {
    self.sdk.leap();
}
```

## Risk

- Leap shrinks us (bad for space control)
- Leap has cooldown (once per 2 ticks)
- Might leap when we shouldn't

## Success Criteria

- Win rate > 6%
- Fewer deaths from being trapped
- Poison barriers constrain opponent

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
