# Experiment 003: Adaptive Strategy & Multiple Approaches

**Date:** 2026-05-08  
**Goal:** Break through the 6% win rate plateau  
**Hypothesis:** Various creative approaches might find an edge against bucatini_v3

## Summary

This experiment tested **multiple different approaches** to break the 6% win rate plateau:

1. Adaptive strategy (length-based weights)
2. Corridor detection
3. Aggressive food priority
4. Flood-fill space estimation
5. Leap strategy
6. Tail-following
7. Split strategy
8. Various weight adjustments

## Results

**All approaches FAILED** - every change either:
- Kept win rate at 6% (no improvement)
- Reduced win rate to 3-5% (regression)
- Catastrophically reduced win rate to 0-1% (disaster)

### Detailed Results

| Approach | Win Rate | Result |
|----------|----------|--------|
| Baseline | 6% | Reference |
| Adaptive strategy (opponent tracking) | 0% | ❌ Catastrophic |
| Corridor detection | 4% | ❌ Failed |
| Aggressive food priority | 3-5% | ❌ Failed |
| Flood-fill space estimation | 0% | ❌ Catastrophic |
| Leap strategy | 5% | ❌ Failed |
| Tail-following | 3% | ❌ Failed |
| Split strategy | 3% | ❌ Failed |
| Increased wall weight | 1% | ❌ Catastrophic |
| Decreased open neighbors | 6% | ❌ No change |
| Larger food scan radius | 5% | ❌ Failed |
| More deterministic tie-breaking | 6% | ❌ No change |
| Removed look-ahead observe | 4% | ❌ Failed |

## Key Findings

### 1. The 6% Algorithm is ROBUST

The current algorithm at commit 652c8ed is surprisingly robust:
- Wall-first priority architecture works
- Scoring-based move selection works
- 10-cell food scanning works
- Open neighbor bonus works

**Any deviation from this baseline tends to break things.**

### 2. Complexity is the Enemy

Every "smart" feature I added made things worse:
- Opponent tracking → 0%
- Flood-fill → 0%
- Tail-following → 3%
- Split → 3%

**Simplicity wins.**

### 3. Parameter Tuning Has Diminishing Returns

Small weight adjustments:
- Increased wall weight → 1% (disaster)
- Decreased open neighbors → 6% (no change)
- Increased food weight → 3-5% (worse)

**The current weights are near-optimal for this algorithm.**

### 4. Bucatini is Simply Better

After testing many approaches, the conclusion is clear:
- Bucatini wins 94% of games consistently
- Our snake plays competently but not exceptionally
- We need a **fundamentally different approach**, not tweaks

## Root Cause Analysis

Why are we stuck at 6%?

### Possible Reasons:

1. **Bucatini has better pathfinding** - They might use A* or similar
2. **Bucatini has better space management** - They might avoid tight spaces better
3. **Bucatini wins head-to-head** - They might have better collision logic
4. **Bucatini grows faster** - They might find/eat food more efficiently
5. **Bucatini uses leap/split effectively** - They might use special abilities

### What We Know:

- We have near 0% wall collisions (fixed)
- We find food reliably (10-cell scan)
- We avoid our body correctly (cache works)
- We avoid opponent head (we skip it)

### What We Don't Know:

- How bucatini handles long-term space
- How bucatini handles head-to-head
- How bucatini uses special abilities
- How bucatini prioritizes decisions

## Lessons Learned

### 1. Don't Fix What Isn't Broken

The base algorithm works well. **Random changes break it.**

### 2. Test ONE Thing at a Time

Some experiments combined multiple changes, making it hard to isolate what worked.

### 3. CPU Budget Matters

Complex features (flood-fill, opponent tracking) might cause CPU overruns.

### 4. We Need Intelligence, Not Complexity

Adding features isn't the answer. We need **smarter decision-making**.

## Next Steps

### Immediate Actions:

1. **Study bucatini behavior** - Observe how they play
2. **Analyze game replays** - See where we lose
3. **Consider completely different architecture** - Maybe MCTS? Maybe learning?

### Long-term Strategy:

1. **Understand the opponent** - What makes bucatini win 94%?
2. **Find our weakness** - Where do we die most often?
3. **Radical innovation** - Maybe we need ML, maybe we need a completely new approach

## Conclusion

**We cannot beat bucatini by tweaking parameters.**

The 6% win rate is a hard ceiling with the current approach. To break through, we need:
- Better understanding of bucatini's strategy
- Fundamental algorithm changes
- Possibly machine learning or advanced search

**Status: STUCK at 6%. Need breakthrough innovation.**

---

*Experiment conducted: 2026-05-08*  
*Approaches tested: 10+*  
*Best result: 6% (baseline)*  
*Worst result: 0% (adaptive strategy)*
