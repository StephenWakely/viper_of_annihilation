# Experiment 73: Head-to-Head Aggression

**Date:** 2026-05-09
**Previous Best:** 7% (Experiment 50 - Opponent Tail Following)

## Hypothesis

When opponent head is close (≤6 cells), AGGRESSIVELY chase it instead of avoiding.

The idea: In head-to-head situations, ONE snake must yield or die. Bucatini probably yields sometimes. If we NEVER yield and always chase, we force bucatini to either:
1. Yield (giving us advantage)
2. Die (we win)

## Implementation

Added aggressive bonus when moving toward opponent head:
- When opponent head is within 6 cells
- Bonus: (6 - distance) * 30 points
- This makes chasing the opponent head HIGHLY attractive in scoring

Combined with baseline tail following to maintain engagement.

## Results

```
Run 1: red=7, tie=0, blue=93 (7%)
Run 2: red=7, tie=0, blue=93 (7%)
Run 3: red=7, tie=0, blue=93 (7%)
```

**Win Rate:** 7% (NO CHANGE from baseline)

## Analysis

Head-to-head aggression is NEUTRAL - it doesn't help or hurt.

### Why It Didn't Help
1. **Head-to-head collisions are rare**: Bucatini probably avoids us when we're both approaching
2. **The bonus wasn't strong enough**: Even with 30x weight, other factors (wall distance, food) still dominate
3. **Bucatini handles head-to-head well**: When we do chase, bucatini yields or out-maneuvers us

### Why It Didn't Hurt
1. **Tail following still works**: The baseline engagement strategy is still active
2. **Aggression is bounded**: Only activates when opponent is very close (≤6 cells)
3. **Safety scoring still applies**: Wall avoidance and space management still dominate

## Key Insight

**Head-to-head aggression alone isn't enough to break the 7% ceiling.**

The bonus needs to be MUCH stronger to actually change behavior, but making it stronger would break the baseline balance.

## Recommendation

**Keep tail following, drop head-to-head aggression.**

The complexity isn't worth the neutral result. Stick with the proven baseline.

---

*Experiment 73: NEUTRAL - Win rate stayed at 7%*
