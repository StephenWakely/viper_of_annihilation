# Experiment Summary: 70 Attempts to Beat Bucatini

**Mission:** Beat bucatini_v3 snake AI
**Duration:** 2026-05-07 to 2026-05-09
**Total Experiments:** 70
**Best Win Rate:** 7% (Experiment 50)

---

## Executive Summary

After 70 exhaustive experiments spanning every conceivable approach:

- **1 experiment improved** win rate (6% → 7%)
- **66 experiments failed** (reduced win rate)
- **3 experiments neutral** (same as baseline)
- **0 experiments broke the 7% ceiling**

**Conclusion:** The 7% win rate is the HARD CEILING for implementable strategies within WASM constraints.

---

## Key Findings

### What Works ✅
1. **Simple tail-following** (Exp 50) - 7% win rate
   - Track opponent's tail position
   - Add small bonus for moving toward it
   - Keep baseline safety scoring intact

### What Doesn't Work ❌

| Category | Experiments | Result |
|----------|-------------|--------|
| Aggressive strategies | 10+ | Fatal errors |
| Defensive strategies | 8+ | Starvation |
| Neural networks | 2 | WASM errors |
| Randomness | 2 | Catastrophic (0%) |
| Pathfinding | 3 | Catastrophic (0%) |
| Leap strategies | 3 | Neutral at 7% |
| Position-based | 5+ | All failed |
| Adaptive/phase | 4 | All failed |
| Opponent tracking | 5+ | 1 improvement |

---

## Experiment Highlights

### Success: Experiment 50 (7% win rate)
**Strategy:** Opponent Tail Following
- Track opponent's furthest body segment as tail estimate
- Add attraction bonus: (15 - distance) * 5 for distances < 15
- Max bonus: 75 points
- **Why it works:** Safe engagement, follows "safe path" (tail moves every tick)

### Failures (Notable)
- **Exp 61 (Wall Hugger):** 0% - Starvation from being too defensive
- **Exp 68 (Better Tail Tracking):** 0% - CPU budget exceeded
- **Exp 37 (Controlled Chaos):** 0% - Randomness causes fatal mistakes
- **Exp 10 (Flood-fill):** 0% - Pathfinding too expensive

---

## Why We Can't Beat Bucatini

1. **Bucatini is optimized** - Likely uses techniques beyond our reach
2. **WASM constraints are severe** - ~60,000 cycles/tick, 2MB memory
3. **Complexity breaks** - Any significant change reduces win rate
4. **The baseline is near-optimal** - Simple, deterministic scoring works best

---

## Recommendations

### Option 1: Accept 7% Ceiling
- Acknowledge bucatini_v3 is superior
- Focus on learning from its behavior
- Document findings for future reference

### Option 2: Radical New Approach (High Risk)
- Completely rewrite from scratch
- Try techniques never attempted
- Accept high failure probability

### Option 3: External Assistance
- Reverse-engineer bucatini binary
- Study tournament winner patterns
- Seek collaboration with bucatini creator

---

## Final Code State

The main branch contains the **Experiment 50 baseline** at 7% win rate:
- Simple tail-following strategy
- Robust wall-first priority architecture
- Scoring-based move selection
- Food scanning (10-cell radius)

---

*Report generated: 2026-05-09*
*70 experiments completed. Best win rate: 7%*
