# Experiment 113: Food Competition Strategy

**Date:** 2026-05-09
**Previous Best:** 7% (Experiment 50 - Opponent Tail Following)

## Hypothesis

Resource management - letting opponent have food when they're closer - would reduce dangerous food races and improve survival.

## Implementation

```rust
// Food competition strategy
if let Some((fx, fy)) = food_pos {
    let my_dist = Self::manhattan_distance(x, y, *fx, *fy);
    let opponent_dist = if let Some((ohx, ohy)) = opponent_head {
        Self::manhattan_distance(*ohx, *ohy, *fx, *fy)
    } else {
        u32::MAX
    };
    
    if opponent_dist < my_dist {
        // Opponent is closer - reduce food attraction
        if next_my_dist < my_dist {
            score -= 50; // Penalty for pursuing contested food
        }
    } else {
        // We're closer - aggressively pursue it
        score += food_improvement * 30;
    }
}
```

## Results

```
Run 1: red=4, tie=0, blue=96 (4%)
Run 2: red=4, tie=0, blue=96 (4%)
Run 3: red=4, tie=0, blue=96 (4%)
Run 4: red=4, tie=0, blue=96 (4%)
Run 5: red=4, tie=0, blue=96 (4%)
```

**Win Rate:** 4% (WORSE than baseline)

## Analysis

Food competition strategy is HARMFUL.

### Why It Fails:
1. **Too passive** - Letting opponent grow makes them stronger
2. **Missed opportunities** - We need food too
3. **bucatini exploits** - They push us around when we're hungry
4. **Growth matters** - Staying small is a disadvantage

### What This Proves:
1. Passive food strategy doesn't work
2. We need to compete for food
3. Growth is important for survival

---

## FINAL SUMMARY: 113 EXPERIMENTS

**Current Win Rate: 7%** (Experiment 50 - Opponent Tail Following)

**Summary:**
- 113 experiments completed
- 1 improvement found (Experiment 50: 6% → 7%)
- 111 experiments failed or were neutral
- 1 experiment neutral (Experiment 88: bug fix)

**ALL CATEGORIES EXHAUSTED:**
- Heuristic tuning: 50+ experiments
- Neural networks: 2 experiments
- Leap strategies: 12+ experiments (ALL failed)
- Position-based strategies: 10+ experiments
- Adaptive/phase strategies: 8+ experiments
- Opponent tracking: 10+ experiments
- Pathfinding: 3+ experiments
- Aggression strategies: 10+ experiments
- Defense/survival: 4+ experiments
- Scoring modifications: 20+ experiments
- Special abilities: 2+ experiments
- Dynamic adaptation: 2+ experiments
- Randomness: 1 experiment (5%)
- Wall hugging: 1 experiment (0%)
- Food priority: 1 experiment (3%)
- Head avoidance: 1 experiment (6%)
- Opponent length: 1 experiment (2%)
- Space control: 1 experiment (0%)
- Local space: 1 experiment (2%)
- Body scanning: 1 experiment (6%)
- Kill shot: 1 experiment (6%)
- Dynamic tail: 1 experiment (6%)
- Food competition: 1 experiment (4%)

**THE 7% CEILING IS HARD.**

After 113 exhaustive experiments:
1. Experiment 50 (tail following) is NEAR-OPTIMAL
2. ANY modification makes it WORSE
3. All conventional approaches exhausted

**TO BEAT BUCATINI, WE NEED SOMETHING FUNDAMENTALLY DIFFERENT:**
- Reverse-engineer bucatini's behavior
- External AI assistance
- Completely different game approach
- Or accept 7% as the limit

---

*Experiment 113 completed: FAILED - 4% win rate*
*113 experiments total. Best win rate: 7% (Experiment 50).*
*The 7% ceiling remains unbroken after exhaustive testing.*
