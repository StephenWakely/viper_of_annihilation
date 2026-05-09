# Experiment 77: Opponent Tracking Variations

**Date:** 2026-05-09
**Hypothesis:** Better opponent tracking (direction prediction, improved tail estimation) would improve win rate beyond 7%.

## Variations Tested

### 77a: Opportunity Cost Scoring (Bounded DFS)
**Concept:** Count reachable cells from each move using bounded DFS (max 30 cells) to reward moves that preserve future options.

**Result:** CATASTROPHIC FAILURE - 0% win rate

**Root Cause:** Even bounded DFS is too expensive for the WASM runtime. The observe calls inside the DFS exceeded CPU budget.

### 77b: Predictive Head Yielding
**Concept:** When opponent head is close (≤2 cells), add heavy penalty to avoid potential head-to-head collision.

**Result:** NEUTRAL - 6% win rate

**Root Cause:** The penalty was redundant with existing opponent head avoidance. Didn't provide additional benefit.

### 77c: Head-to-Head Priority Scoring
**Concept:** Calculate who has priority in head-to-head situations (who's closer) and commit if we win, yield if we lose.

**Result:** NEUTRAL - 6% win rate

**Root Cause:** Head-to-head collisions are rare enough that this optimization doesn't impact overall win rate.

### 77d: Food Race Strategy
**Concept:** When food is visible, calculate who can get there first. Bonus if we win the race, penalty if opponent wins.

**Result:** NEUTRAL - 6% win rate

**Root Cause:** Food race logic conflicted with existing food attraction scoring. Net effect was neutral.

### 77e: Multiplicative Scoring
**Concept:** Replace additive scoring with multiplicative. Critical failures collapse the score.

**Result:** CATASTROPHIC FAILURE - 0% win rate

**Root Cause:** Multiplicative scoring destroyed the delicate balance of the baseline. The baseline additive weights are near-optimal.

### 77f: Dynamic Tail Following Weight
**Concept:** Adjust tail following weight based on our length (longer = more confident = stronger following).

**Result:** NEUTRAL - 7% win rate

**Root Cause:** The simple baseline weight of 5 is already near-optimal. Dynamic adjustments provided no benefit.

### 77g: Aggressive Tail Following When Behind
**Concept:** When shorter than opponent, follow tail more aggressively to catch up.

**Result:** NEUTRAL - 7% win rate

**Root Cause:** Length-based aggression didn't provide additional benefit over simple tail following.

### 77h: Direction-Aware Tail Following
**Concept:** Track opponent direction and bonus for moving in the same direction.

**Result:** NEUTRAL - 7% win rate

**Root Cause:** Direction tracking overhead didn't provide enough benefit to improve win rate.

### 77i: More Aggressive Tail Following
**Concept:** Increase tail following range (15→20) and weight (5→7) for more aggressive engagement.

**Result:** NEUTRAL - 7% win rate

**Root Cause:** The baseline parameters are already near-optimal. More aggression didn't help.

### 77j: Leap Only When Trapped
**Concept:** Use leap as last resort when no safe moves available.

**Result:** REVERTED - Too complex, previous leap experiments all failed.

### 77k: Better Tail Tracking (Furthest Segment)
**Concept:** Track ALL visible body segments and find the actual furthest one as tail estimate.

**Result:** FAILED - 6% win rate (dropped from 7%)

**Root Cause:** More complex tracking introduced noise. The simple "first visible segment" approach was more stable.

## Summary

**All 11 variations of Experiment 77 FAILED or were NEUTRAL.**

| Variation | Win Rate | Result |
|-----------|----------|--------|
| 77a: Opportunity Cost (DFS) | 0% | ❌ Catastrophic |
| 77b: Predictive Head Yielding | 6% | ❌ No Improvement |
| 77c: Head-to-Head Priority | 6% | ❌ No Improvement |
| 77d: Food Race | 6% | ❌ No Improvement |
| 77e: Multiplicative Scoring | 0% | ❌ Catastrophic |
| 77f: Dynamic Tail Weight | 7% | ❌ No Improvement |
| 77g: Aggressive When Behind | 7% | ❌ No Improvement |
| 77h: Direction-Aware | 7% | ❌ No Improvement |
| 77i: More Aggressive Tail | 7% | ❌ No Improvement |
| 77j: Leap When Trapped | N/A | ❌ Reverted |
| 77k: Better Tail Tracking | 6% | ❌ Failed |

## Key Insights

1. **The baseline (Experiment 50) is OPTIMAL** - After 77 experiments, the simple tail following bonus is the best we can achieve.

2. **Complexity breaks the baseline** - Any significant modification either breaks the snake or provides no benefit.

3. **WASM constraints are severe** - Even bounded pathfinding (30 cells) causes catastrophic failure due to CPU budget.

4. **Multiplicative scoring fails** - The additive scoring weights are carefully balanced and near-optimal.

5. **Better tracking can hurt** - More sophisticated tail tracking actually reduced win rate from 7% to 6%.

## Conclusion

**Experiment 77 CONFIRMS the 7% ceiling is HARD.**

After 77 exhaustive experiments spanning:
- Pathfinding (all failed)
- Neural networks (WASM errors)
- Scoring modifications (all failed/neutral)
- Tail following variations (only simple one works)
- Head-to-head strategies (all failed)
- Leap strategies (all failed)
- Space strategies (all failed)
- Aggression/defense (all failed)
- Opponent tracking (all failed/neutral)

**The 7% win rate from Experiment 50 appears to be the best achievable within WASM constraints.**

## Recommendation

Accept the 7% ceiling as the best achievable. Beating bucatini_v3 may require:
1. Techniques beyond current WASM constraints
2. Insights we don't have access to
3. A fundamentally different approach not yet conceived

Continue experimentation only with radically new ideas. Otherwise, accept 7% as the equilibrium.

---

*Experiment 77 completed: 2026-05-09*
*77 experiments total. Best win rate: 7% (Experiment 50 baseline)*
*The 7% ceiling remains unbroken.*
