# Experiment 40: Growth Rate Tracking Strategy

**Date:** 2026-05-09
**Status:** Pending
**Previous Win Rate:** 6%
**Target Win Rate:** ≥10%

---

## Hypothesis

After 39 failed experiments, we propose tracking **GROWTH RATE** rather than absolute values:

**Core Insight:** The RATE at which opponent is growing tells us more than their current length:
- Fast growth = they're finding food easily = go defensive
- Slow growth = they're struggling = go aggressive
- This is dynamic and responsive

Different from Exp 31 (Dynamic Aggression) which tracked absolute length. This tracks RATE OF CHANGE.

---

## Why This Is Different

| Experiment 31 | This Experiment |
|---------------|-----------------|
| Track absolute opponent length | Track GROWTH RATE (delta over time) |
| Static thresholds | Dynamic rate-based decisions |
| Failed due to unreliable length | Rate is more reliable (visible segments) |
| "Are they longer than me?" | "Are they growing faster than me?" |

**Key Difference:** Exp 31 failed because visible body ≠ actual length. But GROWTH RATE of visible body is still meaningful - if they're gaining segments faster, they're doing something right.

---

## Implementation

### Growth Rate Tracking

```rust
struct GrowthTracker {
    our_length_history: [u32; 10],
    opp_length_history: [u32; 10],
    history_index: usize,
}

fn calculate_growth_rate(&self) -> (i32, i32) {
    // Calculate rate over last N ticks
    // Returns (our_rate, opp_rate)
}

fn get_strategy_based_on_rate(our_rate: i32, opp_rate: i32) -> Strategy {
    if opp_rate > our_rate + 2 {
        Strategy::Defensive  // They're growing faster!
    } else if our_rate > opp_rate + 2 {
        Strategy::Aggressive // We're winning!
    } else {
        Strategy::Balanced
    }
}
```

### Strategy Switching

- **Defensive:** Higher wall weight, more space bonus, less food priority
- **Aggressive:** Higher food priority, chase opponent, take risks
- **Balanced:** Normal baseline behavior

---

## Expected Outcomes

### Best Case (Win Rate ≥10%)
- Growth rate is a reliable indicator
- We adapt faster than bucatini
- Rate-based decisions are more robust than absolute values

### Neutral Case (Win Rate 5-7%)
- Growth rate doesn't provide actionable insights
- Bucatini's growth rate is similar to ours
- No meaningful improvement

### Worst Case (Win Rate <3%)
- Growth rate tracking is noisy/unreliable
- Strategy switching causes confusion
- Worse than static baseline

---

## Risk Assessment

**Risk Level:** MEDIUM

**Why it might work:**
- Rate is more reliable than absolute length
- Dynamic adaptation to game state
- Different from all previous experiments
- Captures "momentum" of the game

**Why it might fail:**
- Growth rate might be noisy
- Strategy switching might cause instability
- Bucatini might have similar growth rate
- Experiment 31 already showed length-based strategies fail

---

## Testing Protocol

1. Build: `cargo build --release --target=wasm32-unknown-unknown`
2. Benchmark: `snake_runtime -r our.wasm -b bucatini_v3.wasm --json`
3. Sample: ≥100 games
4. Record: red/tie/blue/win_rate

---

## Rollback Plan

If win rate <4%:
1. Revert to baseline
2. Document failure
3. Consider if dynamic strategies are fundamentally wrong

---

*Created: 2026-05-09*
*Experiment #40 of unknown total*
