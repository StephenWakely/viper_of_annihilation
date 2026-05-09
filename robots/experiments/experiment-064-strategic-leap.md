# Experiment 64: Strategic Leap Usage

**Date:** 2026-05-09
**Hypothesis:** Using leap strategically (not just for speed) will create positional advantages and poison barriers that confuse bucatini.

## Theory

Leap mechanics:
- Can leap once every 2 ticks
- Must move BEFORE leaping
- Consumes tail (shrink by 1)
- Leaves poison where tail WAS

Previous leap experiments failed because:
- Ex 33: Leap trap - too passive, poison didn't constrain enough
- Ex 54: Leap barrier - wrong timing, shrunk too much

NEW APPROACH:
1. **Leap when longer than opponent** - we can afford length loss
2. **Leap toward opponent** - poison lands between us, blocking their path
3. **Leap to escape** - when trapped or in danger
4. **Leap spam in endgame** - create chaos when both snakes are long

## Implementation

Add leap decision logic:
```rust
// Check if we can and should leap
if self.can_leap() {
    let opponent_len = self.estimate_opponent_length();
    let our_len = self.sdk.get_length();
    
    // Leap if we're longer and close to opponent
    if our_len > opponent_len + 2 && opponent_distance < 10 {
        self.leap();
    }
}
```

## Expected Outcome

- Win rate: 7% → 10-12%
- Poison barriers force opponent errors
- Length advantage makes leap sustainable

## Risk Assessment

**High risk**: Leap consumes length, could cause starvation if overused.

## Test Plan

1. Build WASM
2. Run 100 games vs bucatini_v3
3. Record: red/tie/blue/win_rate
4. Compare to 7% baseline
