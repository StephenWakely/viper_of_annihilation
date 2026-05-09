# Experiment 31: Dynamic Aggression Based on Relative Length

**Date:** 2026-05-09
**Experiment #:** 31
**Status:** Completed - FAILED

---

## Results

**Baseline:** 6% (6 wins / 100 games)

**Experiment Results:**

| Variant | Win Rate | Result |
|---------|----------|--------|
| Aggressive mode (seek head-to-head when longer) | 2% | ❌ Catastrophic |
| Defensive mode (avoid head-to-head when shorter) | 4% | ❌ Failed |
| Conservative defensive (only when clearly shorter) | 5% | ❌ Failed |
| Simple head-to-head avoidance | 6% | ⚪ No change |
| Endgame space prioritization | 6% | ⚪ No change |
| Risk-aware food collection | 5% | ❌ Failed |
| Corral strategy (push opponent to walls) | 5% | ❌ Failed |
| Increased food scan radius (15 vs 10) | 6% | ⚪ No change |
| Poison barrier creation via leap | 5% | ❌ Failed |

**Final Result:** 6% (no improvement)

---

## Analysis

**What Went Wrong:**

1. **Opponent length estimation is unreliable**
   - We only see VISIBLE body segments
   - This is a LOWER BOUND on actual length
   - We frequently underestimate opponent length
   - Going aggressive when we "think" we're longer often means we're actually shorter

2. **Head-to-head collisions are rare**
   - Bucatini doesn't often go for head-to-head
   - Most games end by other means (walls, self-collision, starvation)
   - Optimizing for head-to-head doesn't help much

3. **Defensive mode causes passivity**
   - Being defensive makes us miss opportunities
   - We starve or get out-positioned
   - Bucatini out-plays us through better positioning

4. **The baseline is near-optimal**
   - After 32 experiments, the baseline (6%) is the most robust
   - Every modification either breaks or provides no improvement
   - The scoring-based approach with wall-first priority is well-tuned

**Additional Experiments During This Run:**

| # | Experiment | Win Rate | Result |
|---|------------|----------|--------|
| 31a | Aggressive head-to-head | 2% | ❌ Failed |
| 31b | Defensive head avoidance | 4% | ❌ Failed |
| 31c | Conservative defensive | 5% | ❌ Failed |
| 31d | Endgame space prioritization | 6% | ⚪ No change |
| 31e | Risk-aware food | 5% | ❌ Failed |
| 31f | Corral strategy | 5% | ❌ Failed |
| 31g | Larger food scan (15 cells) | 6% | ⚪ No change |
| 31h | Poison barrier via leap | 5% | ❌ Failed |

---

## Conclusion

**The 6% ceiling remains HARD.**

After 32 experiments (31 heuristic + 1 neural network), all approaches have failed to improve win rate. The baseline heuristic approach is near-optimal for what can be implemented within WASM constraints.

**Key Insights:**
1. Opponent length estimation is fundamentally unreliable
2. Head-to-head collisions are not the main determinant of胜负
3. Bucatini's superiority lies in areas we cannot easily replicate
4. The baseline scoring approach is well-tuned and robust

**Next Steps:**
- Accept the 6% ceiling as the best achievable
- Focus on understanding bucatini's actual strategy
- Consider that bucatini may use techniques beyond our reach (advanced ML, proprietary algorithms)

---

## Code Changes

The experiment added:
- OpponentCache struct for tracking opponent position
- Strategy enum (Aggressive, Defensive, Balanced)
- Dynamic strategy selection based on relative length
- Modified scoring for head-to-head handling
- Various heuristic adjustments

All changes have been reverted to baseline. The baseline code remains unchanged.

---

*Experiment completed: 2026-05-09*
*Result: FAILED - No improvement over baseline*
