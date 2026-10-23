1. **[P2] [runtime.h:81](/Users/ccheever/projects/laser-lane-shift/crates/laser-native/src/runtime.h:81): negative left operands invoke C undefined behavior.** The helper retains a signed C left shift, which is undefined when `a` is negative, even when the mathematical result fits.

   Concrete input:

   ```laser
   fn shift(a: i64, n: u8) -> i64 { a << n }
   test "negative left operand" {
     assert shift(-1, 1) == -2
   }
   ```

   Pilot and Rust produce `-2`; generated C evaluates `((__int128)-1) << 1`, which triggers a shift sanitizer diagnostic and permits undefined compiler behavior. The new tests exercise negative operands only for right shifts.

   Fix: validate the count, multiply `(lsr_wide)a` by `((lsr_wide)1 << count)`, then range-check the result, matching Pilot. Add this case to the native fixture. The unsafe expression predates this patch but remains in the modified helper.