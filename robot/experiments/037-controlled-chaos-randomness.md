# Experiment 37: Controlled Chaos Strategy

**Date:** 2026-05-09
**Status:** Pending
**Previous Win Rate:** 6%
**Target Win Rate:** ≥10%

---

## Hypothesis

After 36 failed experiments with deterministic strategies, we propose that **bucatini_v3 may be tuned against predictable behavior**. Adding controlled randomness to our move selection might:

1. Break bucatini's pattern recognition
2. Create unexpected situations it doesn't handle well
3. Introduce variance that works in our favor

**Core Insight:** In competitive games, predictable optimal play can be exploited. Introducing controlled chaos might create opportunities.

---

## Why This Is Different

| Previous Approach | This Approach |
|-------------------|---------------|
| Deterministic scoring | Randomness injected into scores |
| Always pick best move | Pick from top 2-3 moves randomly |
| Predictable patterns | Unpredictable behavior |
| Exploitable by ML | Harder to predict/counter |

**Never tried before:** All 36 previous experiments were deterministic. This introduces controlled stochasticity.

---

## Implementation

### Random Score Perturbation

```rust
// Add small random variation to scores
let random_factor = (rand::random::<i32>() % 21) - 10; // -10 to +10
score += random_factor;
```

### Top-N Random Selection

```rust
// Instead of picking best move, pick randomly from top 3
let mut candidates: Vec<(Direction, i32)> = all_moves
    .iter()
    .sorted_by_key(|(_, score)| -score)
    .take(3)
    .cloned()
    .collect();

// Random pick from top 3
let chosen = candidates[rand::random::<usize>() % candidates.len()];
```

### Safety Constraints (Critical)

Randomness MUST have hard safety limits:
- Never choose a move that leads to immediate death
- Wall collision probability = 0%
- Self-collision probability = 0%
- Only randomize among SAFE moves

---

## Expected Outcomes

### Best Case (Win Rate ≥10%)
- Bucatini can't predict our patterns
- Creates situations it handles poorly
- Variance works in our favor

### Neutral Case (Win Rate 5-7%)
- Randomness doesn't significantly help
- Bucatini handles random play well
- No meaningful change

### Worst Case (Win Rate <3%)
- Randomness causes fatal mistakes
- Bucatini exploits our unpredictability
- Safety constraints insufficient

---

## Risk Assessment

**Risk Level:** MEDIUM-HIGH

**Why it might work:**
- First non-deterministic experiment
- Breaks pattern-based counters
- Creates variance (could help or hurt)
- Bucatini might be ML-tuned against deterministic play

**Why it might fail:**
- Randomness inherently suboptimal
- Bucatini might handle random play well
- Safety constraints might not catch all edge cases

---

## Testing Protocol

1. Build: `cargo build --release --target=wasm32-unknown-unknown`
2. Benchmark: `snake_runtime -r our.wasm -b bucatini_v3.wasm --json`
3. Sample: ≥100 games
4. Record: red/tie/blue/win_rate

---

## Rollback Plan

If win rate <4%:
1. Revert to deterministic baseline
2. Analyze which random moves caused deaths
3. Consider if randomness is fundamentally wrong approach

---

*Created: 2026-05-09*
*Experiment #37 of unknown total*
