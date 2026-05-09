# Experiment 47: Limited Multi-Step Lookahead

## Date: 2026-05-09

## Hypothesis

Previous pathfinding attempts (BFS/A*) failed because they were TOO EXPENSIVE. But what if we do a VERY LIMITED lookahead - just 2-3 steps, with strict limits?

**Key insight:** Bucatini might be winning by looking ahead further than we do. Our baseline only looks 1 step ahead.

**Strategy:**
- For each candidate move, simulate 2-3 steps ahead
- Count how many safe positions we'd have after those steps
- Pick the move that leaves us with MOST options

**Strict limits:**
- Max 20 nodes visited per move evaluation
- Max 3 steps deep
- Early exit if we find a dead end

## Why This Might Work

1. Bucatini might use lookahead
2. 1-step lookahead is myopic - leads to dead ends
3. Limited lookahead might catch traps before we enter them
4. Previous BFS was unbounded - this is STRICTLY bounded

## Implementation

```rust
fn evaluate_move_with_lookahead(start_x, start_y, move_dir, depth=2) -> i32 {
    // BFS from the position after move_dir
    // Count reachable cells within 'depth' steps
    // Return count as score
}

// For each candidate move:
//   score = evaluate_move_with_lookahead(x, y, dir, depth=2)
// Pick move with highest score
```

## Risk

- Still might be too expensive
- Might not capture long-term strategy
- Could cause CPU budget issues

## Success Criteria

- Win rate > 6%
- Fewer deaths from traps
- CPU usage under budget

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
