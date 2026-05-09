# Experiment 46: Ultra-Simple Survival

## Date: 2026-05-09

## Hypothesis

After 45 failed experiments with INCREASING complexity, what if the answer is DECREASED complexity?

**Ultra-Simple Strategy:**
1. Avoid walls (always)
2. Avoid bodies (always)
3. Go toward food ONLY if it's within 3 cells and safe
4. Otherwise, just go STRAIGHT

**Philosophy:** The baseline has too many factors competing. Let's try MINIMALIST decision-making.

## Why This Might Work

1. Less complexity = fewer bugs
2. Bucatini might be simple too
3. "Go straight" is often the best move (snake physics)
4. Previous experiments added complexity - maybe we need to REMOVE it

## Implementation

```rust
// Check if food is very close and safe
if food_dist <= 3 && path_to_food_is_safe {
    return direction_toward_food;
}

// Otherwise, just go straight
if is_safe(current_direction) {
    return current_direction;
}

// If can't go straight, pick any safe move
return any_safe_move();
```

## Risk

- Too passive
- Miss food opportunities
- Bucatini might out-growth us

## Success Criteria

- Win rate > 6%
- Simpler code
- More consistent behavior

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
