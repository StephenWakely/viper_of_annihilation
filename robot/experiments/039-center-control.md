# Experiment 39: Center Control Strategy

**Date:** 2026-05-09
**Status:** Pending
**Previous Win Rate:** 6%
**Target Win Rate:** ≥10%

---

## Hypothesis

After 38 failed experiments, we propose a fundamentally different spatial strategy: **CONTROL THE CENTER**.

**Core Insight:** The center of the arena has:
- Maximum escape routes (all 4 directions available)
- Maximum flexibility to change direction
- Minimum wall constraints
- Best position to react to opponent

Instead of just "avoiding walls," we ACTIVELY seek center positions.

---

## Why This Is Different

| Previous Approach | This Approach |
|-------------------|---------------|
| "Don't hit walls" (passive) | "Go to center" (active) |
| Wall avoidance as penalty | Center proximity as bonus |
| Experiment 13: Wall weight (failed at 1%) | Opposite approach - seek center |
| Reactive safety | Proactive positioning |

**Key Difference:** Exp 13 made walls MORE important (too defensive, starved). This experiment makes CENTER more important (proactive positioning).

---

## Implementation

### Center Bonus Scoring

```rust
// Calculate distance from center
let center_x = width / 2;
let center_y = height / 2;
let dist_from_center = manhattan_distance(nx, ny, center_x, center_y);

// Bonus for being closer to center
let max_dist = (width.max(height) / 2) as i32;
let current_dist = dist_from_center as i32;
let center_bonus = ((max_dist - current_dist) / max_dist) * 200;
score += center_bonus;
```

### Strategy

1. Calculate distance from center for each candidate move
2. Add significant bonus for moves that reduce distance to center
3. Balance with safety (don't sacrifice safety for center)

---

## Expected Outcomes

### Best Case (Win Rate ≥10%)
- Center control provides tactical advantage
- More escape routes when threatened
- Bucatini gets pushed to edges
- We can react faster to threats

### Neutral Case (Win Rate 5-7%)
- Bucatini also controls center well
- Center advantage doesn't translate to wins
- No meaningful improvement

### Worst Case (Win Rate <3%)
- Center is dangerous (exposed to all directions)
- Bucatini exploits our center-seeking
- We get surrounded or trapped

---

## Risk Assessment

**Risk Level:** MEDIUM

**Why it might work:**
- Center has most options/flexibility
- Different from all previous spatial strategies
- Bucatini might be edge-focused
- Better reaction time from center

**Why it might fail:**
- Center is exposed (no wall protection)
- Bucatini might also seek center
- Experiment 13 showed spatial tuning is delicate
- Might sacrifice food for center position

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
3. Consider if spatial strategies are fundamentally exhausted

---

*Created: 2026-05-09*
*Experiment #39 of unknown total*
