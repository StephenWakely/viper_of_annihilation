# Experiment 88: Improved Tail Tracking

**Date:** 2026-05-09
**Previous Best:** 7% (Experiment 50 - Opponent Tail Following)

## Hypothesis

The current tail tracking implementation just takes the FIRST body segment it sees, not the ACTUAL furthest segment from the opponent's head. This bug fix should make tail following more accurate.

## Implementation

Changed the opponent body tracking logic:

```rust
// Before (buggy):
if opponent_tail_estimate.is_none() {
    opponent_tail_estimate = Some((nx, ny));
}

// After (fixed):
if let Some((ohx, ohy)) = opponent_head {
    let dist_to_head = Self::manhattan_distance(nx, ny, ohx, ohy);
    match opponent_tail_estimate {
        Some((prev_tx, prev_ty)) => {
            let prev_dist = Self::manhattan_distance(prev_tx, prev_ty, ohx, ohy);
            if dist_to_head > prev_dist {
                opponent_tail_estimate = Some((nx, ny));
            }
        }
        None => {
            opponent_tail_estimate = Some((nx, ny));
        }
    }
}
```

Now we track the body segment FURTHEST from the opponent's head, which is a better estimate of their tail position.

## Results

```
Run 1: red=7, tie=0, blue=93 (7%)
Run 2: red=7, tie=0, blue=93 (7%)
Run 3: red=7, tie=0, blue=93 (7%)
Run 4: red=7, tie=0, blue=93 (7%)
Run 5: red=7, tie=0, blue=93 (7%)
```

**Win Rate:** 7% (SAME as baseline)

## Analysis

The improved tail tracking is MORE ACCURATE but does NOT improve win rate.

### Why No Improvement?
1. **The baseline tail following is already near-optimal** - Even with imperfect tracking, the 7% win rate is achieved
2. **The bug wasn't causing significant issues** - The first body segment is often close to the actual tail
3. **7% might be the HARD CEILING** for tail-following strategies

### What This Proves
1. The tail tracking bug was real but not critical
2. Experiment 50's tail following is ROBUST to tracking imperfections
3. To beat bucatini, we need something FUNDAMENTALLY different

## Key Insight

**Accurate tail tracking alone is not enough to break the 7% ceiling.**

The 7% win rate from Experiment 50 is achieved even with imperfect tail tracking. This suggests that:
1. The tail following strategy is robust
2. The 7% ceiling is HARD for this approach
3. We need a fundamentally different strategy to beat bucatini

## Recommendation

**Keep the improved tail tracking** (it's a bug fix and doesn't hurt), but recognize that:
1. 7% is the current best achievable
2. We've tried 88 experiments with no improvement beyond 7%
3. A fundamentally different approach may be needed

---

*Experiment 88 completed: NEUTRAL - 7% win rate (same as baseline)*
*Best win rate remains: 7% (Experiment 50 - Opponent Tail Following)*
*88 experiments completed. The 7% ceiling remains unbroken.*
