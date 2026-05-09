# Experiment 38: Space Ratio Strategy

**Date:** 2026-05-09
**Status:** Pending
**Previous Win Rate:** 6%
**Target Win Rate:** ≥10%

---

## Hypothesis

After 37 failed experiments focusing on ABSOLUTE metrics (our space, our food, our safety), we propose optimizing for RELATIVE advantage:

**Maximize: (Our Accessible Space) / (Opponent Accessible Space)**

**Core Insight:** Winning isn't about having lots of space - it's about having MORE SPACE than the opponent. This is a fundamentally different optimization target.

---

## Why This Is Different

| Previous Approach | This Approach |
|-------------------|---------------|
| Maximize absolute space | Maximize SPACE RATIO |
| Self-focused optimization | Relative/competitive optimization |
| Experiments 10, 22, 30f: Flood-fill failed | Different goal (ratio vs absolute) |
| "How much space do I have?" | "How much MORE space do I have?" |

**Key Difference:** Previous flood-fill experiments tried to count absolute space and use thresholds. This experiment uses flood-fill to compute a RATIO, which is a fundamentally different decision criterion.

---

## Implementation

### Bounded Flood-Fill for Space Estimation

```rust
fn estimate_accessible_space(&self, start_x, start_y, max_cells: u32) -> u32 {
    // Bounded flood-fill, stops at max_cells
    // Returns count of accessible cells
}
```

### Space Ratio Scoring

```rust
let our_space = estimate_accessible_space(my_head_x, my_head_y, 500);
let opp_space = estimate_accessible_space(opp_head_x, opp_head_y, 500);

// Avoid division by zero
let ratio = if opp_space > 0 { our_space as f32 / opp_space as f32 } else { 2.0 };

// Score based on ratio
score += (ratio * 1000.0) as i32;
```

### For Each Candidate Move

1. Estimate our space from candidate position
2. Estimate opponent space from their current position
3. Compute ratio
4. Score move based on ratio

---

## Expected Outcomes

### Best Case (Win Rate ≥10%)
- Space ratio creates relative advantage
- Bucatini doesn't optimize for ratio
- We systematically gain advantage

### Neutral Case (Win Rate 5-7%)
- Bucatini also implicitly optimizes space ratio
- No significant advantage gained
- Flood-fill too expensive for reliable use

### Worst Case (Win Rate <3%)
- Flood-fill too expensive, causes timeouts
- Ratio calculation wrong, leads to bad decisions
- Bucatini exploits our space-seeking behavior

---

## Risk Assessment

**Risk Level:** MEDIUM-HIGH

**Why it might work:**
- Fundamentally different optimization target
- Relative advantage matters more than absolute
- Previous flood-fill failures were for different goals
- Bucatini likely uses absolute, not relative metrics

**Why it might fail:**
- Flood-fill expensive (CPU budget)
- Experiments 10, 22, 30f already failed with flood-fill
- Ratio might not be the right metric
- Bucatini might also optimize relative space

---

## Testing Protocol

1. Build: `cargo build --release --target=wasm32-unknown-unknown`
2. Benchmark: `snake_runtime -r our.wasm -b bucatini_v3.wasm --json`
3. Sample: ≥100 games
4. Record: red/tie/blue/win_rate

---

## Rollback Plan

If win rate <4%:
1. Revert to baseline
2. Document failure
3. Consider if relative metrics are fundamentally wrong

---

*Created: 2026-05-09*
*Experiment #38 of unknown total*
