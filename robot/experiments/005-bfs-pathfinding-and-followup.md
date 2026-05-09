# Experiment 005: BFS Pathfinding and Follow-up Experiments

## Date
2026-05-08

## Previous Win Rate
6% (6 wins / 100 games)

## Summary
This experiment encompasses multiple attempts to improve win rate through:
1. BFS pathfinding to food
2. Head-to-head collision detection
3. Hyper-aggressive food seeking
4. 2-step lookahead scoring
5. Randomized decision making
6. Conservative opponent behavior
7. Food interception strategy

**All experiments FAILED.** Win rates ranged from 0% to 6%, with most being worse than baseline.

---

## Experiment 15: BFS Pathfinding to Food
**Date:** 2026-05-08
**Win Rate:** 0% (CATASTROPHIC)

### Hypothesis
Our heuristic-based move scoring only looks 1-2 steps ahead. BFS pathfinding would find optimal paths to food while avoiding traps.

### Implementation
- Bounded BFS (max 40 nodes)
- Path validation via flood-fill
- Fallback to heuristic if pathfinding fails

### Result
**0% win rate - catastrophic failure**

### Root Cause
- BFS found paths that became invalid by execution time
- Safety validation was too aggressive
- Path backtracking had bugs
- Arena size assumptions were wrong (used 32x32, actual may differ)

### Lessons
- Pathfinding adds complexity that breaks the robust baseline
- Real-time path validation is hard
- Fallback logic introduces bugs

---

## Experiment 16: Head-to-Head Collision Detection
**Date:** 2026-05-08
**Win Rate:** 1%

### Hypothesis
We lose head-to-head collisions. Detecting and avoiding losing collisions would improve survival.

### Implementation
- Predict collision points
- Yield when we would lose
- Heavy penalty for moves leading to losing collisions

### Result
**1% win rate - worse than baseline**

### Root Cause
- Overly defensive - avoided too many moves
- Missed opportunities to win head-to-head
- Complexity introduced bugs

### Lessons
- Defensive play doesn't work against bucatini
- Head-to-head isn't the main problem

---

## Experiment 17: Hyper-Aggressive Food Seeking
**Date:** 2026-05-08
**Win Rate:** 3%

### Hypothesis
We need to grow faster to win. Prioritizing food more aggressively would help.

### Implementation
- Increased food improvement weight from 60 to 150
- Massive bonuses for close food (500/300/150/80)

### Result
**3% win rate - worse than baseline**

### Root Cause
- Aggression caused risky moves
- Died more often going for food
- Bucatini out-survives us even when we get food faster

### Lessons
- Growth rate isn't the bottleneck
- Survival > food acquisition

---

## Experiment 18: 2-Step Lookahead Scoring
**Date:** 2026-05-08
**Win Rate:** 3%

### Hypothesis
Looking 2 steps ahead would improve long-term planning without full BFS complexity.

### Implementation
- For each candidate move, find best second move
- Score based on second move's open space
- Weight: 15 points per lookahead score

### Result
**3% win rate - worse than baseline**

### Root Cause
- Lookahead added CPU cost
- Didn't address real problem
- Complexity without benefit

### Lessons
- Simple heuristics work better than complex lookahead
- CPU budget matters

---

## Experiment 19: Randomized Decision Making
**Date:** 2026-05-08
**Win Rate:** 3%

### Hypothesis
Deterministic logic might be exploited by bucatini. Randomness could break patterns.

### Implementation
- Added random noise (+/- 5) to move scores
- Random selection for close scores

### Result
**3% win rate - worse than baseline**

### Root Cause
- Randomness made play inconsistent
- Good deterministic moves were overridden
- Bucatini doesn't exploit patterns

### Lessons
- Deterministic play is better
- Randomness hurts consistency

---

## Experiment 20: Conservative Opponent Behavior
**Date:** 2026-05-08
**Win Rate:** 6%

### Hypothesis
When opponent is nearby, prioritize safety over food to avoid head-to-head deaths.

### Implementation
- Detect opponent within 5 cells
- Penalty for moving closer to opponent
- Bonus for moving away

### Result
**6% win rate - no change**

### Root Cause
- Too conservative - didn't change behavior enough
- Head-to-head isn't the main problem

### Lessons
- Small changes don't matter
- Need fundamental breakthrough

---

## Experiment 21: Food Interception Strategy
**Date:** 2026-05-08
**Win Rate:** 4%

### Hypothesis
Position ourselves between opponent and food to cut them off.

### Implementation
- Track opponent head and food position
- Bonus for being closer to food than opponent
- Bonus for moving toward interception point

### Result
**4% win rate - worse than baseline**

### Root Cause
- Blocking makes us vulnerable
- Bucatini finds alternative paths
- Sacrificed safety for ineffective blocking

### Lessons
- Blocking doesn't work
- Simple food seeking is better

---

## Overall Conclusion: 15+ Experiments, All Failed

### Pattern
Every experiment either:
1. **Kept us at 6%** (no improvement)
2. **Reduced win rate** (regression)
3. **Catastrophically broke** (0-1%)

### Key Insight
**The 6% baseline is near-optimal for this architecture.**

Parameter tuning doesn't work. Feature additions break the baseline. Complexity is the enemy.

### What We've Tried (and Failed)
- BFS/A* pathfinding
- Head-to-head collision handling
- Aggressive food seeking
- Defensive play
- Multi-step lookahead
- Randomization
- Opponent blocking
- Flood-fill space estimation
- Weight tuning (10+ variations)

### What Works
- Wall-first priority architecture
- Simple heuristic scoring
- 1-step lookahead
- Deterministic decision making
- Basic food scanning

### Next Steps
We need a **fundamentally different approach**, not incremental improvements:

1. **Understand bucatini** - How do they win 94% of games?
2. **New architecture** - Something completely different from current heuristic approach
3. **Machine learning** - Train a policy network
4. **Accept the challenge** - Bucatini might simply be better

### Critical Realization
**We cannot beat bucatini by tweaking parameters.** After 15+ experiments, it's clear that incremental changes don't work. We need breakthrough innovation or a completely different approach.

---

*Experiment documented: 2026-05-08*
*Status: All experiments failed. Need fundamental breakthrough.*
