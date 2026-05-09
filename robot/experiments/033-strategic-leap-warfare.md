# Experiment 33: Strategic Leap Warfare

**Date:** 2026-05-09
**Hypothesis:** Using leap strategically to create poison barriers can trap bucatini and force errors.

---

## The Problem with Previous Leap Experiments

Experiments 11 and 25 tried leap but failed:
- **Experiment 11 (Leap Strategy)**: 5% - Used leap for mobility/speed
- **Experiment 25 (Leap-First Strategy)**: 0% - Leap every opportunity, catastrophic

Both approaches treated leap as a **mobility tool** rather than a **weapon**.

---

## Core Insight: Poison as Territory Control

Leap mechanics:
1. Leap once per 2 ticks
2. Must move before leaping  
3. **Leaves poison at old tail position**
4. Consumes one tail segment

**Key realization**: Poison is PERMANENT and **kills on contact**. If we can strategically place poison to:
- Block bucatini's escape routes
- Herd bucatini toward our body
- Create "no-go" zones that limit bucatini's space

We can force bucatini into mistakes.

---

## Approach: Poison Barrier Warfare

### Phase 1: Identify Leap Opportunities

Leap when ALL conditions are met:
1. **Safe to leap**: We have enough length (≥3 segments)
2. **Poison placement valuable**: Old tail position will block bucatini
3. **Not trapping ourselves**: Leap won't reduce our space too much

### Phase 2: Strategic Poison Placement

**Target scenarios:**
1. **Corridor blocking**: When bucatini is in a narrow corridor, leap to place poison behind them
2. **Corner herding**: Place poison to push bucatini toward corners
3. **Escape route denial**: When bucatini is near us, place poison to block their retreat

### Phase 3: Length Management

Leap reduces length by 1. We need to:
- Collect food to replenish length
- Only leap when we have "spare" length
- Balance poison placement vs survival

---

## Implementation Strategy

### Leap Decision Algorithm

```rust
fn should_leap(&self) -> bool {
    // Only leap if we have enough length
    if get_length() < 5 { return false; }
    
    // Check if leap cooldown is ready
    if !leap_ready() { return false; }
    
    // Get our tail position (where poison will be placed)
    let tail_pos = get_tail_position();
    
    // Check if poison at tail_pos would block bucatini
    if would_poison_block_opponent(tail_pos) {
        return true;
    }
    
    // Check if we're in a safe position to leap
    if is_safe_after_leap() {
        return true;
    }
    
    false
}
```

### Poison Blocking Detection

```rust
fn would_poison_block_opponent(tail_pos: (u32, u32)) -> bool {
    // If opponent is within 5 cells of our tail
    // AND moving toward our tail
    // AND poison would cut off their path
    // Then return true
}
```

---

## Expected Outcomes

### Best Case (Win Rate: 10-15%)
- Poison barriers successfully trap bucatini
- Bucatini makes errors trying to avoid poison
- We win by forcing bucatini into walls or our body

### Medium Case (Win Rate: 7-9%)
- Some successful poison placements
- Moderate pressure on bucatini
- Slight improvement over baseline

### Worst Case (Win Rate: 0-4%)
- Leap reduces our length too much
- We starve or get trapped
- Poison placement doesn't affect bucatini

---

## Why This Might Work When Others Failed

1. **Different use of leap**: Not for mobility, but for territory control
2. **Passive pressure**: Poison works even when we're not directly engaging
3. **Forces bucatini to react**: They must avoid our poison, limiting their options
4. **Cumulative effect**: Multiple poison trails create increasingly dangerous territory

---

## Risk Assessment

**Risk Level:** HIGH

**Risks:**
- Length reduction causes starvation
- Leap timing wrong, traps ourselves
- Bucatini simply avoids our poison
- CPU budget overrun from poison tracking

**Mitigations:**
- Only leap when length ≥ 5
- Strict bounds on poison tracking
- Fallback to baseline if leap causes issues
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

**Result: FAILED** - Strategic leap warfare made performance worse.

### What Went Wrong

1. **Length reduction**: Leaping reduces our length, making us more vulnerable to starvation and less able to control space.

2. **Ineffective poison placement**: The poison trails we created weren't strategically positioned to trap bucatini. Bucatini easily avoided them.

3. **Opportunity cost**: The ticks spent evaluating leap opportunities could have been used for better food collection.

4. **Premature leaping**: We leaped when we should have been growing, putting us at a length disadvantage.

### Key Learnings

1. **Poison isn't powerful enough**: The poison barriers we created didn't significantly constrain bucatini's movement.

2. **Length matters**: Being shorter than bucatini is a disadvantage in space control.

3. **Leap is risky**: Any use of leap that reduces length is dangerous unless it provides immediate, significant benefit.

### Conclusion

After 33 experiments, the 6% win rate remains the HARD CEILING. The leap warfare approach failed because:
- Poison placement wasn't effective enough to trap bucatini
- Length reduction hurt our survival
- The complexity added decision overhead without meaningful benefit

**Recommendation**: All heuristic approaches have been exhausted. The 6% ceiling appears to be the best achievable within WASM constraints.
