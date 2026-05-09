# Experiment 37: Split-and-Harass Strategy

**Date:** 2026-05-09
**Status:** Pending
**Previous Win Rate:** 6%
**Target Win Rate:** ≥10%

---

## Hypothesis

After 36 failed experiments with single-snake strategies, we propose using **split strategically** to create two threats:

1. **Early split** (as soon as length >= 9)
2. **Main snake** plays conservatively, collects food
3. **Secondary snake** harasses opponent, creates pressure
4. Two snakes = double the threat, double the confusion

**Core Insight:** Bucatini is designed to play against ONE snake. Two snakes might create situations it doesn't handle well.

---

## Why This Is Different

| Previous Approach | This Approach |
|-------------------|---------------|
| Single snake always | Two snakes after split |
| Experiment 12: Split failed | Different implementation |
| Split when "safe" | Split IMMEDIATELY at length 9 |
| Both snakes play same | Different roles (main vs harasser) |

**Key Difference from Exp 12:** 
- Exp 12 split when "safe" (rarely happened)
- This experiment splits IMMEDIATELY at length 9
- Assigns different roles to each snake
- Harasser snake plays aggressively

---

## Implementation

### Split Trigger
```rust
if should_split && length >= 9 && !has_split {
    split();
    has_split = true;
}
```

### Two-Snake State Machine
```rust
enum SnakeRole {
    Main,      // Conservative, collects food
    Harasser,  // Aggressive, pressures opponent
}

// Each snake instance knows its role
// Main: play normally
// Harasser: chase opponent head, create chaos
```

### Harasser Behavior
- Chase opponent head aggressively
- Force opponent into defensive moves
- Create pressure without caring about growth
- Sacrifice if needed to trap opponent

---

## Expected Outcomes

### Best Case (Win Rate ≥10%)
- Two snakes overwhelm bucatini
- Harasser forces mistakes
- Bucatini can't handle dual threats

### Neutral Case (Win Rate 5-7%)
- Bucatini handles two snakes well
- Split doesn't provide advantage
- No meaningful improvement

### Worst Case (Win Rate <3%)
- Two small snakes easier to kill
- Both snakes vulnerable
- Complexity causes bugs

---

## Risk Assessment

**Risk Level:** HIGH

**Why it might work:**
- Bucatini designed for 1v1, not 1v2
- Harasser creates unpredictable pressure
- Split was tried before but differently
- Two snakes = double the threats

**Why it might fail:**
- Two small snakes = easier targets
- Bucatini might handle this well
- Complexity adds bugs
- Experiment 12 already failed with split

---

## Testing Protocol

1. Build: `cargo build --release --target=wasm32-unknown-unknown`
2. Benchmark: `snake_runtime -r our.wasm -b bucatini_v3.wasm --json`
3. Sample: ≥100 games
4. Record: red/tie/blue/win_rate

---

## Rollback Plan

If win rate <4%:
1. Revert to single-snake baseline
2. Document failure
3. Consider if multi-snake approach is fundamentally wrong

---

*Created: 2026-05-09*
*Experiment #37 of unknown total*
