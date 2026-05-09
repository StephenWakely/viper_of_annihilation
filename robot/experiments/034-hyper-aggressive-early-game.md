# Experiment 34: Hyper-Aggressive Early Game

**Date:** 2026-05-09
**Hypothesis:** Sacrificing early safety for rapid length growth will create a dominant mid-game position.

---

## The Problem with Current Approach

Current baseline:
- Win rate: 6%
- Survival: 200-300+ ticks
- **We survive well but lose confrontations**

**Root cause hypothesis**: We're too defensive, allowing bucatini to control space and out-grow us.

---

## Core Insight: Length = Power

In snake, length provides:
1. **Space control**: Longer snake = more territory blocked
2. **Safety margin**: Longer snake can afford more risks
3. **Threat**: Longer snake is more intimidating (bucatini may yield)

**Strategy**: Go ALL-IN on early food collection, even at cost of safety.

---

## Approach: Aggressive Early, Defensive Late

### Phase 1: Aggressive (ticks 0-50)
- **Priority**: Food above all else
- **Risk tolerance**: HIGH
- **Wall distance bonus**: REDUCED (accept closer walls)
- **Food weight**: INCREASED (much stronger attraction)
- **Space bonus**: REDUCED (accept tighter spaces for food)

### Phase 2: Transition (ticks 50-100)
- Gradually shift to balanced play
- If ahead in length: Maintain aggression
- If behind: Increase defense

### Phase 3: Defensive (ticks 100+)
- Standard survival play
- Use length advantage to control space

---

## Implementation Strategy

### Dynamic Weight Adjustment

```rust
fn get_weights(&self, tick: u32, my_length: u32, opp_length: u32) -> Weights {
    if tick < 50 {
        // Aggressive early game
        Weights {
            wall_distance: 20,      // Reduced from 50
            food_attraction: 150,   // Increased from 60
            open_space: 30,         // Reduced from 100
            straight_bonus: 25,
        }
    } else if tick < 100 {
        // Transition
        Weights {
            wall_distance: 40,
            food_attraction: 80,
            open_space: 70,
            straight_bonus: 25,
        }
    } else {
        // Defensive late game
        Weights {
            wall_distance: 50,
            food_attraction: 60,
            open_space: 100,
            straight_bonus: 25,
        }
    }
}
```

### Tick Tracking

We need to track game ticks. Since we can't use static mut, we'll track ticks locally:
```rust
let mut tick_count: u32 = 0;
loop {
    tick_count += 1;
    // use tick_count for strategy decisions
}
```

---

## Expected Outcomes

### Best Case (Win Rate: 15-25%)
- Rapid early growth creates length advantage
- Bucatini can't catch up
- We dominate mid-game with length control
- Significant win rate improvement

### Medium Case (Win Rate: 8-12%)
- Some early aggression pays off
- Moderate length advantage
- Slight improvement over baseline

### Worst Case (Win Rate: 0-3%)
- Too aggressive, die early
- Starve or wall-collision
- Catastrophic failure

---

## Why This Might Work When Others Failed

1. **Different philosophy**: Previous experiments were about optimization, not paradigm shift
2. **Exploits timing**: Bucatini may also be conservative early; we can out-aggress
3. **Length snowball**: Once ahead, harder for bucatini to catch up
4. **Forces bucatini to react**: We set the pace, they respond

---

## Risk Assessment

**Risk Level:** VERY HIGH

**Risks:**
- Early death from wall collision
- Starvation from risky food collection
- Bucatini out-aggresses us
- Tick tracking bugs

**Mitigations:**
- Still have minimum safety checks (no 0 wall distance)
- Fallback to baseline if tick count unreliable
- Test incrementally

---

## Success Criteria

**Improvement:** Win rate ≥ 8% (33% relative improvement)
**Acceptable:** Win rate 6-7% (neutral)
**Failure:** Win rate < 5% (revert)

---

*Experiment designed: 2026-05-09*
*Experiment completed: 2026-05-09*
*Status: FAILED*

---

## Results

**Win Rate: 4%** (down from 6% baseline)

**Result: FAILED** - Hyper-aggressive early game made performance worse.

### What Went Wrong

1. **Early deaths**: Being too aggressive caused premature wall collisions and deaths.

2. **Bucatini matched aggression**: Bucatini also plays aggressively early, so we didn't gain an advantage.

3. **Safety matters**: The baseline's conservative approach, while limiting wins, ensures survival. Sacrificing safety hurt more than it helped.

4. **Length doesn't guarantee victory**: Even if we grew faster, bucatini's superior decision-making still won confrontations.

### Key Learnings

1. **Aggression without precision is self-destructive**: Being aggressive requires precise execution, which our heuristic can't provide.

2. **Bucatini is well-tuned**: Bucatini likely already uses an aggressive early game if that's optimal.

3. **Survival is necessary but not sufficient**: We survive well (200-300 ticks) but still lose. The problem isn't survival, it's execution.

### Conclusion

After 35 experiments, the 6% win rate remains the HARD CEILING. The hyper-aggressive approach failed because:
- Early aggression caused premature deaths
- Bucatini matches our aggression
- Safety is more important than we thought

**Final Assessment**: All heuristic approaches have been exhausted. The 6% ceiling appears to be the best achievable within WASM constraints.
