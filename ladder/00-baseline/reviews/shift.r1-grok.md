The review covers the full diff, including the omitted middle. I'll read that section and the shift-operand rules it claims to follow.The shift change is a small guard. The rest of the diff deletes native object support and fixtures, so I am checking whether that leaves Pilot and the emitters disagreeing.The Pilot change matches the shift rule for the original program. The rest of the diff makes native execution disagree with Pilot, and the new test never runs those cases.

1. `crates/laser-native/src/lower/calls.rs:230` (and the deleted `lower/access.rs` conflict path). Call lowering no longer records places held by earlier arguments, so a later read of an `inout` place is emitted as a normal access. Pilot still traps that with `E_ACCESS_CONFLICT` ("read conflicts with an exclusive view"), including for a local list. The same deletion removes object-handle checks, iteration reservations, and read-scope reserves, and `tests/native/objects.lsr` is deleted, so the suite no longer compares verdicts.

```laser
let mut ys: List<i53> = [1]
ys.push(ys.len() as i53)
```

Pilot traps. Native C and Rust push and leave `ys` as `[1, 1]`.

```laser
object type Cell = { n: i53 }
let a = Cell { n: 1 }
let b = a
b.n = 2
```

Pilot leaves `a.n == 2` and `a == b`. Native refuses the object record.

Fix: restore the held-argument conflict check and the object reservation lowering. Keep `tests/native/objects.lsr`.

2. `crates/laser-native/src/runtime.h:80` and `crates/laser-native/src/runtime.rs:95`. `k_*_shr` / `shr` still take both operands as the left operand's machine type. `crates/laser-pilot/src/eval/expr.rs:573` now evaluates a shift whenever both sides are integers and checks the count against the left width, which is what LLP 0007 P14 requires. Native Rust then fails to compile a count whose Rust type differs. Native C converts the count to that narrow type before the range check, so a count outside the low bits becomes a different shift.

```laser
fn take(b: u8, n: size) -> u8 { b >> n }
```

`take(128, 256)` traps in Pilot with `E_OVERFLOW` (256 is not a valid `u8` shift count). The C emitter truncates `256` to `0` and returns `128`. The Rust emitter does not compile `k_u8::shr(u8, u64)`.

`tests/conformance/numeric/shift_operands.lsr:14` only uses `count = 2`, which fits in `u8`, and it is not a native lockstep fixture.

Fix: give the shift helpers a wide count (`i128` / `lsr_wide`), run the existing negative and `>= width` check on that value, and add `take(128, 256)` to the native lockstep tests.

3. `crates/laser-native/src/lower.rs:168`. A record whose form is not `value` is left unregistered. Frozen records used to lower as value records. This program from the deleted tail of `tests/native/records.lsr` ran natively and now refuses at the use:

```laser
frozen type Limits = { depth: i53, names: List<string> }
fn deeper(l: Limits) -> Limits { { ..l, depth: l.depth + 1 } }
```

Pilot still evaluates it. Fix: register `frozen` records as value records again, and put that test back.

4. `crates/laser-native/src/lower/calls.rs:294` and the deleted `ExprKind::Bytes` / `Builtin::ViewToList` arms. `bytes.len`, `string.byte_len`, `list.is_empty`, `bytes.view`, `view.to_list`, and `view.to_bytes` now hit `E_UNSUPPORTED`, and a `b"..."` literal is refused in `lower.rs`. Pilot still runs them. This case was removed from `tests/native/library.lsr`:

```laser
let backing = b"abcdef"
assert backing.len() == 6 as size
assert backing.view().to_bytes() == b"abcdef"
```

Fix: restore those builtin arms and the `Bytes` literal, and restore the native test.
