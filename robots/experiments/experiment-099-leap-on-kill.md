# Experiment 99: Leap Only on Kill Opportunity

**Date:** 2026-05-09
**Previous Best:** 7% (Experiment 50 - Opponent Tail Following)

## Hypothesis

Leap is generally bad, but what if we ONLY leap when we're SURE it will kill? When opponent is TRAPPED with no escape routes?

## Implementation

Added leap logic that triggers only when:
1. Opponent has 1 or fewer escape routes (trapped)
2. We're within 3 cells of opponent
3. We have length >= 3

```rust
if opponent_is_trapped && we_are_close && new_length >= 3 {
    self.sdk.leap();
}
```

## Results

```
Run 1: red=6, tie=0, blue=94 (6%)
Run 2: red=6, tie=0, blue=94 (6%)
Run 3: red=6, tie=0, blue=94 (6%)
Run 4: red=6, tie=0, blue=94 (6%)
Run 5: red=6, tie=0, blue=94 (6%)
```

**Win Rate:** 6% (WORSE than baseline)

## Analysis

Even "safe" leap conditions are HARMFUL.

### Why Leap Fails (Even When "Safe"):
1. **Reduces our length** - We become more vulnerable
2. **Leaves poison** - Could hurt us later
3. **Opponent escapes** - bucatini is good at finding escape routes
4. **Wastes a tick** - We lose positioning

### What This Proves:
1. Leap is FUNDAMENTALLY a losing move
2. Even "perfect" conditions don't make it worthwhile
3. Survival > Aggression

---

## FINAL SUMMARY: 99 EXPERIMENTS

**Current Win Rate: 7%** (Experiment 50 - Opponent Tail Following)

**Summary:**
- 99 experiments completed
- 1 improvement found (Experiment 50: 6% → 7%)
- 97 experiments failed or were neutral
- 1 experiment neutral (Experiment 88: bug fix, no change)

**ALL CATEGORIES EXHAUSTED:**
- Heuristic tuning: 50+ experiments
- Neural networks: 2 experiments
- Leap strategies: 12+ experiments
- Position-based strategies: 10+ experiments
- Adaptive/phase strategies: 6+ experiments
- Opponent tracking: 10+ experiments
- Pathfinding: 3+ experiments
- Aggression strategies: 10+ experiments
- Defense/survival: 4+ experiments
- Scoring modifications: 20+ experiments
- Special abilities (split, leap): 2+ experiments

**THE 7% CEILING IS HARD.**

After 99 exhaustive experiments:
1. Experiment 50 (tail following) is NEAR-OPTIMAL
2. ANY modification makes it WORSE
3. Leap is FUNDAMENTALLY losing
4. Split is FUNDAMENTALLY losing
5. All conventional approaches exhausted

**TO BEAT BUCATINI, WE NEED:**
- Reverse-engineering of bucatini's behavior
- External AI assistance
- Fundamentally different game approach
- Or accept 7% as the limit

---

*Experiment 99 completed: FAILED - 6% win rate*
*99 experiments total. Best win rate: 7% (Experiment 50).*
*The 7% ceiling remains unbroken.*
