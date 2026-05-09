# Experiment 45: Panic Mode

## Date: 2026-05-09

## Hypothesis

What if the snake dies not because of poor normal play, but because it fails to handle EMERGENCY situations properly?

**Panic Mode:** When open neighbors <= 1 (immediate danger), IGNORE all other scoring and ONLY focus on finding ANY safe move.

**Normal Mode:** Use regular scoring when open neighbors >= 2.

**Key insight:** Previous experiments never had a distinct "emergency" mode. They just adjusted weights. Panic mode is a COMPLETELY different decision process.

## Implementation

```rust
let open_neighbors = count_open_neighbors(...);

if open_neighbors <= 1 {
    // PANIC MODE: Just find ANY safe move
    // Ignore food, ignore straight preference, ignore everything
    // Just don't die!
    for dir in all_directions {
        if is_safe(dir) {
            return dir;
        }
    }
} else {
    // NORMAL MODE: Use regular scoring
    return score_and_pick_best();
}
```

## Why This Might Work

1. Many deaths might happen in "panic" situations
2. Regular scoring might make risky choices when we should just survive
3. Bucatini might handle emergencies better
4. Clean separation between normal and emergency play

## Risk

- Panic mode might be too aggressive
- Might miss recovery opportunities
- Could cause oscillating behavior

## Success Criteria

- Win rate > 6%
- Fewer deaths from being trapped
- Better emergency handling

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
