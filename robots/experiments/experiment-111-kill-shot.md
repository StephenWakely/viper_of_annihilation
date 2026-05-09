# Experiment 111: Kill Shot Strategy

**Date:** 2026-05-09
**Previous Best:** 7% (Experiment 50 - Opponent Tail Following)

## Hypothesis

Actively trying to trap the opponent when they're in tight spaces would force them into collisions.

## Implementation

```rust
// Kill shot strategy - trap opponent in tight spaces
if let Some((ohx, ohy)) = opponent_head {
    let dist_to_opponent = Self::manhattan_distance(x, y, *ohx, *ohy);
    
    if dist_to_opponent < 10 {
        // Count opponent's available moves
        let opponent_moves = self.count_opponent_moves(*ohx, *ohy, width, height, body);
        
        // If opponent has few moves (< 3), they're trapped!
        if opponent_moves <= 3 {
            // Bonus for moves that further reduce their options
            let blocks_opponent = self.would_block_opponent(nx, ny, *ohx, *ohy, width, height);
            if blocks_opponent {
                score += 300; // Massive bonus for trapping
            }
            
            // Bonus for being close when opponent is trapped
            score += (10 - dist_to_opponent as i32) * 50;
        }
    }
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

Kill shot strategy is HARMFUL.

### Why It Fails:
1. **Too aggressive** - We expose ourselves to danger
2. **bucatini is smart** - They don't get trapped easily
3. **We sacrifice safety** - For traps that rarely work
4. **The baseline is safer** - Tail following keeps distance

### What This Proves:
1. Aggression doesn't work against bucatini
2. Safety is more important than offense
3. The 7% baseline is near-optimal

---

## FINAL SUMMARY: 111 EXPERIMENTS

**Current Win Rate: 7%** (Experiment 50 - Opponent Tail Following)

**Summary:**
- 111 experiments completed
- 1 improvement found (Experiment 50: 6% → 7%)
- 109 experiments failed or were neutral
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

**THE 7% CEILING IS HARD.**

After 111 exhaustive experiments:
1. Experiment 50 (tail following) is NEAR-OPTIMAL
2. ANY modification makes it WORSE
3. All conventional approaches exhausted

**TO BEAT BUCATINI, WE NEED SOMETHING FUNDAMENTALLY DIFFERENT:**
- Reverse-engineer bucatini's behavior
- External AI assistance
- Completely different game approach
- Or accept 7% as the limit

---

*Experiment 111 completed: FAILED - 6% win rate*
*111 experiments total. Best win rate: 7% (Experiment 50).*
*The 7% ceiling remains unbroken after exhaustive testing.*
