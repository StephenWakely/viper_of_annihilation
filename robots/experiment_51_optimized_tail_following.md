# Experiment 51: Optimized Tail Following Parameters - RESULTS

**Date:** 2026-05-09
**Previous Win Rate:** 7% (Experiment 50)
**Final Win Rate:** 7% (NO IMPROVEMENT)

---

## Summary

**RESULT: FAILED TO IMPROVE** - After extensive testing of tail following variations and alternative strategies, the win rate remained at 7%.

---

## What Was Tested

### 1. Tail Following Parameter Tuning
| Config | Distance | Weight | Max Bonus | Win Rate |
|--------|----------|--------|-----------|----------|
| F (baseline) | 15 | 5 | 75 | 7% |
| G | 15 | 7 | 105 | 7% |
| K | 20 | 7 | 140 | 7% |
| Dominant | 20 | 15 | 300 | 7% |

**Finding:** Parameter tuning alone cannot break through the 7% ceiling.

### 2. Alternative Strategies

| Strategy | Description | Win Rate |
|----------|-------------|----------|
| Predictive Tail Following | Bonus for predicted future tail position | 7% |
| Aggressive Pressure | Stronger bonus (weight 12) | 7% |
| Herding (Nearest Body) | Pressure toward nearest body segment | 6% |
| Same-Side Pressure | Bonus for same arena half as opponent | 6% |
| Increased Food Scan | Radius 10 → 15 | 7% |
| Stronger Space Emphasis | Open neighbors bonus increased | 6% |
| Aggressive Food Seeking | Extra food bonus when close | 5% |
| Our Tail Avoidance | Penalty for moving toward our tail | 3% |
| Head Shadowing | Stay behind opponent's head | 6% |

---

## Key Findings

### 1. The 7% Ceiling is HARD

After testing 10+ variations, none broke through to 8%. The simple tail following from Experiment 50 appears to be near-optimal for this approach.

### 2. Parameter Tuning Has Diminishing Returns

Increasing the tail following bonus weight from 5 to 15 (3x) made no difference. The bonus is either effective at 7% or not effective at all.

### 3. Alternative Strategies Often Hurt Performance

Many "creative" strategies actually reduced win rate:
- Herding: 6%
- Same-side pressure: 6%
- Aggressive food: 5%
- Tail avoidance: 3%

### 4. The Baseline is Robust

The Experiment 50 implementation (simple tail following with weight 5, distance 15) appears to be the optimal configuration.

---

## What Works

**ONLY THE EXPERIMENT 50 BASELINE WORKS** at 7%:
- Simple tail following
- Distance threshold: 15
- Weight: 5
- Max bonus: 75

---

## What Doesn't Work

1. **Parameter tuning** - Changing weight or distance doesn't help
2. **Predictive following** - Doesn't add value over simple tracking
3. **Aggressive variants** - Stronger bonuses don't improve results
4. **Herding strategies** - Nearest-body pressure is worse
5. **Position-based strategies** - Same-side, shadowing don't help
6. **Food priority changes** - Increasing food focus hurts
7. **Self-avoidance** - Tail avoidance is harmful
8. **Space emphasis** - Stronger space bonuses hurt

---

## Conclusion

**The 7% win rate ceiling is HARD for tail-following-based strategies.**

After 51 experiments:
- 50 heuristic experiments: 49 failed/neutral, 2 improved (Ex 50: 7%)
- 2 neural network experiments: Both failed with WASM errors

**The 7% from Experiment 50 is the best achievable with current approach.**

---

## Next Steps

To beat bucatini, we need:
1. A fundamentally different approach (not tail following variations)
2. Better understanding of bucatini's strategy
3. Possibly external assistance or reverse engineering

**Recommendation:** Pause experimentation and analyze bucatini behavior more deeply, or try a completely different strategy class.

---

*Experiment 51 completed: 2026-05-09*
*Result: FAILED - No improvement beyond 7%*
*Total experiments: 51*
*Best win rate: 7% (Experiment 50)*
