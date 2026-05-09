# Experiment 36: Phase-Based Adaptive Strategy

**Date:** 2026-05-09
**Status:** Pending
**Previous Win Rate:** 6%
**Target Win Rate:** ≥10%

---

## Hypothesis

After 35 failed experiments with static heuristics, we propose a **phase-based adaptive strategy** that fundamentally changes behavior based on game progression rather than using a single static scoring function.

**Core Insight:** Different game phases have different optimal strategies:
- **Early Game (ticks 0-100):** Aggressive growth, take risks for food
- **Mid Game (ticks 100-300):** Balanced play, maintain space advantage
- **Late Game (ticks 300+):** Survival-first, force opponent into mistakes

This approach was NOT previously tried in its systematic form. Previous "adaptive" experiments (14, 24, 31) failed because they adapted based on unreliable metrics (opponent length, health). This experiment adapts based on **tick count** - a reliable, deterministic metric.

---

## Implementation Plan

### Phase Detection
```rust
enum GamePhase {
    Early,    // 0-100 ticks
    Mid,      // 100-300 ticks  
    Late,     // 300+ ticks
}

fn get_phase(&self) -> GamePhase {
    match self.tick_count {
        0..=100 => GamePhase::Early,
        101..=300 => GamePhase::Mid,
        _ => GamePhase::Late,
    }
}
```

### Phase-Specific Scoring

**Early Game (Aggressive Growth):**
- Food attraction: +100 (maximize growth)
- Wall distance: +30 (take calculated risks)
- Open space: +50 (maintain options)
- Straight bonus: +30 (efficiency)
- Risk tolerance: Higher

**Mid Game (Balanced Control):**
- Food attraction: +60 (balanced)
- Wall distance: +50 (standard)
- Open space: +100 (space control)
- Straight bonus: +25
- Risk tolerance: Medium

**Late Game (Survival First):**
- Food attraction: +40 (only safe food)
- Wall distance: +70 (very defensive)
- Open space: +150 (maximum space)
- Straight bonus: +20
- Risk tolerance: Very low

### Key Differences from Previous Failed Experiments

| Experiment | Why It Failed | This Experiment |
|------------|---------------|-----------------|
| #14 Dynamic Weights | Weights changed too frequently | Phases change slowly, stably |
| #24 Dynamic Aggression | Based on unreliable length | Based on reliable tick count |
| #31 Dynamic Aggression | Opponent length estimation broken | No opponent dependency |

---

## Expected Outcomes

### Best Case (Win Rate ≥10%)
- Phase transitions create strategic depth
- Early aggression builds advantage
- Late game survival forces opponent errors
- Bucatini's static strategy gets exploited

### Neutral Case (Win Rate 5-7%)
- Phase transitions don't provide significant advantage
- Bucatini adapts well to all phases
- No meaningful improvement

### Worst Case (Win Rate <3%)
- Phase transitions cause confusion
- Wrong phase parameters
- Strategy switches at wrong times

---

## Implementation Details

### Modified score_move Function

```rust
fn score_move(&self, ..., phase: GamePhase) -> i32 {
    let (wall_weight, food_weight, space_weight) = match phase {
        GamePhase::Early => (30, 100, 50),
        GamePhase::Mid => (50, 60, 100),
        GamePhase::Late => (70, 40, 150),
    };
    
    score += min_wall_dist * wall_weight;
    score += food_improvement * food_weight;
    score += open_neighbors * space_weight;
    // ... rest of scoring
}
```

### Tick Counter

```rust
let mut tick_count: u32 = 0;

// In game loop:
tick_count += 1;
let phase = self.get_phase(tick_count);
```

---

## Testing Protocol

1. Build: `cargo build --release --target=wasm32-unknown-unknown`
2. Benchmark: `snake_runtime -r our.wasm -b bucatini_v3.wasm --json`
3. Sample: ≥100 games
4. Record: red/tie/blue/win_rate

---

## Risk Assessment

**Risk Level:** MEDIUM

**Why this might work:**
- Fundamentally different from all 35 previous experiments
- Uses reliable metric (tick count)
- Matches game theory: different phases need different strategies
- Bucatini likely uses static strategy

**Why this might fail:**
- Phase boundaries might be wrong
- Weight values might need tuning
- Bucatini might also adapt

---

## Rollback Plan

If win rate <4%:
1. Revert to baseline static scoring
2. Document failure
3. Analyze phase-by-phase performance to learn

---

*Created: 2026-05-09*
*Experiment #36 of unknown total*
