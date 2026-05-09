# Experiment 29: Neural Network Policy

**Date:** 2026-05-09
**Status:** FAILED - Runtime errors in WASM

---

## Objective

Implement a minimal neural network policy to break the 6% win rate ceiling that heuristic approaches have hit after 28 experiments.

---

## Approach

### Architecture
- **Input:** 40 features encoding game state
  - Direction encoding (4)
  - Wall distances (4)
  - Body proximity (4)
  - Opponent proximity (4)
  - Food direction (4)
  - Open space (4)
  - Risk scores (4)
  - Space availability (4)
  - Position normalization (4)
- **Hidden:** 16 neurons with ReLU activation
- **Output:** 4 values (score for each direction)
- **Total parameters:** ~704 (well under WASM size limits)

### Implementation Details
- Fixed-point arithmetic (Q8.8 format) to avoid floating-point
- Stack-based arrays only - NO heap allocations
- Unrolled forward pass to reduce stack pressure

### Feature Encoding
1. **Direction one-hot:** Current movement direction
2. **Wall distances:** Normalized distance to walls in each cardinal direction
3. **Body proximity:** Inverse distance to our own body segments
4. **Opponent proximity:** Distance to opponent head
5. **Food direction:** Vector toward nearest food
6. **Open space:** Estimated accessible space in each direction
7. **Risk scores:** Composite risk assessment per direction
8. **Position:** Normalized position in arena

---

## Results

### Build Status
✅ WASM builds successfully (37KB)

### Runtime Status
❌ **CRITICAL FAILURE** - WASM validation errors during execution

```
thread '<unnamed>' panicked at src/lib.rs:137:17:
RED WASM failed validation
```

### Root Cause Analysis

The neural network implementation causes runtime panics in the WASM environment. Despite:
- Removing all heap allocations
- Using stack-based arrays only
- Adding defensive division-by-zero checks
- Simplifying the network architecture

The WASM runtime still reports validation failures. This suggests:
1. Possible stack overflow from deep function calls
2. Invalid memory access in the fixed-point arithmetic
3. Some undefined behavior in the Rust-to-WASM compilation

### Attempts to Fix
1. ✅ Removed Vec allocations - still fails
2. ✅ Used fixed-size arrays - still fails
3. ✅ Unrolled forward pass - still fails
4. ✅ Added defensive checks - still fails
5. ✅ Simplified network - still fails

---

## Conclusion

**FAILED** - The neural network approach, while theoretically sound, encounters fundamental runtime issues in the WASM environment that prevent it from being a viable solution.

### Lessons Learned
1. WASM has strict runtime constraints that are difficult to satisfy with complex computations
2. Fixed-point arithmetic, while avoiding floating-point, introduces its own complexity
3. Stack-based computation may still overflow in constrained environments
4. The snake_runtime validation is very strict and panics on any runtime error

### Next Steps
Given that:
- Heuristic approaches are exhausted (28 experiments, all failed or neutral)
- Neural network approach has fundamental WASM compatibility issues

**Recommendation:** Explore alternative approaches:
1. **Simpler ML:** Try an even more minimal network (8 hidden neurons, fewer features)
2. **Hybrid approach:** Use neural network only for specific decisions (e.g., head-to-head)
3. **Different architecture:** Try decision trees or rule-based systems learned from data
4. **Investigate WASM limits:** Profile CPU cycle usage to understand constraints better

---

## Code Changes

### New Files
- `src/nn.rs` - Neural network implementation
- `src/policy.rs` - Policy that uses the network

### Modified Files
- `src/snake.rs` - Integrated neural policy
- `src/lib.rs` - Added module declarations

### Reverted
All changes reverted due to runtime failures.

---

*End of Experiment 29*
