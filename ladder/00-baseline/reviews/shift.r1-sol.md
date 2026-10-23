1. **[P1] Heterogeneous shifts remain broken natively** — [crates/laser-pilot/src/eval/expr.rs:573](/Users/ccheever/projects/laser-lane-shift/crates/laser-pilot/src/eval/expr.rs:573).
   Pilot now accepts mixed integer types, but both native runtimes still declare shift helpers with identically typed operands. For `fn shift(n: size) -> u8 { (128 as u8) >> n }`, Rust emission fails because the count is `u64`. With `shift(256)`, C narrows the count to `u8` zero before checking it, returning `128` where Pilot traps `E_OVERFLOW`. **Fix:** accept a lossless wide count in both native runtimes, validate before conversion, and test valid and invalid heterogeneous counts across all three executors.

2. **[P1] Removing argument reservations changes checked-program behavior** — [crates/laser-native/src/lower/calls.rs:311](/Users/ccheever/projects/laser-lane-shift/crates/laser-native/src/lower/calls.rs:311).
   Removing `hold` and conflict tracking allows later arguments to access an exclusively reserved receiver. Concrete input:
   ```laser
   test "conflict" {
     let mut ys: List<i53> = [1]
     ys.push(ys.len() as i53)
   }
   ```
   Pilot traps `E_ACCESS_CONFLICT`; native C appends successfully. The deleted objects fixture explicitly covered this local-list case. **Fix:** restore argument conflict tracking for ordinary calls, methods, and builtins, plus its regression test.

3. **[P1] Previously supported object and frozen records are rejected** — [crates/laser-native/src/lower.rs:168](/Users/ccheever/projects/laser-lane-shift/crates/laser-native/src/lower.rs:168).
   Requiring `Form::Value` removes native support for both other record forms. For example, `object type Cell = { n: i53 }` with `fn make() -> Cell { Cell { n: 1 } }` now produces `E_UNSUPPORTED`; replacing `object` with `frozen` also regresses. **Fix:** restore record registration, object IR/runtime/emitter support, and the removed object and frozen-record tests.

4. **[P1] Byte literals lose native lowering** — [crates/laser-native/src/lower.rs:752](/Users/ccheever/projects/laser-lane-shift/crates/laser-native/src/lower.rs:752).
   Removing the `ast::Lit::Bytes` arm sends previously supported literals to “this literal” rejection. Concrete input: `test "bytes" { assert b"a" == b"a" }` passes Pilot but now fails native compilation. **Fix:** restore the bytes IR variant and both emitter implementations, retaining literal coverage.

5. **[P1] Existing native library operations are removed** — [crates/laser-native/src/lower/calls.rs:294](/Users/ccheever/projects/laser-lane-shift/crates/laser-native/src/lower/calls.rs:294).
   The reduced dispatch removes length operations, `is_empty`, byte views, and view copying. For example, `test "length" { assert "abc".byte_len() == 3 as size }` now receives `E_UNSUPPORTED`, independently of the byte-literal regression. **Fix:** restore the removed dispatch cases and `ViewToList` lowering/emission, together with the deleted library tests.

6. **[P2] Deleting the baseline destroys required historical evidence** — `ladder/00-baseline/measures.jsonl:1` (deleted).
   The diff deletes all recorded baseline measurements and their programs, contrary to LLP 0008 §6.4’s requirement to retain measurement history. It also deletes the measuring script, so `node scripts/ladder.mjs summary --rung 00-baseline` cannot run. **Fix:** restore the baseline directory and script; the shift fix requires none of these deletions.