# Experiment 89: Phase-Based Strategy

**Date:** 2026-05-09
**Hypothesis:** Different game phases (early/mid/late) require different strategies.

## Approach

- **Early game (0-100 ticks):** More aggressive food seeking
- **Mid game (100-300 ticks):** Balanced baseline
- **Late game (300+ ticks):** More defensive, prioritize space

## Implementation

Added phase-based scoring adjustments:
- Early game: Extra bonus for close food (≤3 cells)
- Late game: Extra bonus for open space (≥3 neighbors)

## Results

**Win Rate: 6%** (down from 7% baseline)

## Analysis

Phase-based strategy FAILED. The carefully tuned baseline weights are near-optimal across all game phases.

### Why It Failed

1. **Phase transitions disrupted balance:** Adding phase-specific bonuses broke the delicate scoring equilibrium
2. **Early aggression caused deaths:** Extra food bonus led to riskier moves
3. **Late game defense came too late:** By tick 300, position was already determined
4. **Bucatini handles all phases well:** No phase-specific weakness to exploit

## Conclusion

Phase-based adaptation FAILED. The Experiment 50 baseline is optimal across all game phases.

**Next Steps:** Continue searching for fundamentally different approaches. The 7% ceiling remains.
