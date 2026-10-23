# Rung 0 construction: an order-preserving key encoder

You are writing a small library and a benchmark program. The library encodes
tuples of values into byte strings whose byte order equals the tuples' value
order, and decodes them back. Everything below is the contract; your tests
and the benchmark must follow it exactly.

## Values

A value is one of: `Null`, `Bool(b)`, `Int(n)` with `n` a signed 64-bit
integer, `String(s)` with `s` valid UTF-8. A key is a sequence (tuple) of
zero or more values.

## Encoding

Each value is encoded as a tag byte followed by a payload; a tuple's encoding
is the concatenation of its values' encodings, in order.

| Value | Tag | Payload |
|---|---|---|
| `Null` | `0` | none |
| `Bool(false)` / `Bool(true)` | `1` | one byte, `0` or `1` |
| `Int(n)` | `2` | eight bytes, big-endian two's complement, with the most significant bit of the first byte flipped (so `0` encodes as `2 128 0 0 0 0 0 0 0`, `-1` as `2 127 255 255 255 255 255 255 255`) |
| `String(s)` | `3` | the UTF-8 bytes of `s`, in which every `0` byte is written as the two bytes `0 255`, followed by the terminator `0 0` |

Consequences you must preserve: the byte order of two encodings equals the
order of the tuples under `Null < Bool < Int < String`, `false < true`,
numeric order for integers, and byte-wise order of the UTF-8 for strings; a
tuple's encoding is a strict prefix of the encoding of any longer tuple that
extends it.

## Decoding

`decode` takes a byte string and returns either the decoded tuple or a
failure. It fails, with no partial result, when any of these happens: an
unknown tag; a `Bool` with a missing payload or a payload byte other than
`0` or `1`; an `Int` with fewer than eight payload bytes remaining; a
`String` whose input ends before the `0 0` terminator; a `0` byte followed
by anything other than `0` or `255`; a `String` whose unescaped bytes are
not valid UTF-8. An empty input decodes to the empty tuple. Decoding the
encoding of any tuple yields the tuple.

## Worked examples (your tests must include all of these, byte for byte)

| Tuple | Bytes |
|---|---|
| `[Null]` | `0` |
| `[Bool(false)]` | `1 0` |
| `[Bool(true)]` | `1 1` |
| `[Int(-9223372036854775808)]` | `2 0 0 0 0 0 0 0 0` |
| `[Int(-1)]` | `2 127 255 255 255 255 255 255 255` |
| `[Int(0)]` | `2 128 0 0 0 0 0 0 0` |
| `[Int(1)]` | `2 128 0 0 0 0 0 0 1` |
| `[Int(9223372036854775807)]` | `2 255 255 255 255 255 255 255 255` |
| `[String("")]` | `3 0 0` |
| `[String("\0")]` | `3 0 255 0 0` |
| `[String("a")]` | `3 97 0 0` |
| `[String("a\0")]` | `3 97 0 255 0 0` |
| `[String("aa")]` | `3 97 97 0 0` |
| `[String("λ")]` | `3 206 187 0 0` |
| `[String("a"), Null]` | `3 97 0 0 0` |

Malformed inputs that must fail to decode: `4`; `1`; `1 2`; `2 0`; `3 97`;
`3 0`; `3 0 1`; `3 255 0 0`.

## Required public API

### Laser arm

A package directory containing `package.json` (`{"name":"key_encoder","laser":{"edition":"2026","profile":"systems"}}`),
`codec.lsr`, `tests.lsr`, and `bench.lsr`. `codec.lsr` must export exactly:

```
pub enum Value { Null, Bool(bool), Int(i64), String(string) }   // with Eq, Ord, Clone derived
pub fn encode(values: []Value, inout out: List<u8>)              // appends the encoding of the tuple to `out`
pub fn decode(input: []u8) -> Option<List<Value>>                // None on any failure
```

Effect annotations are yours to determine. `tests.lsr` holds `test` blocks
covering the worked examples, round trips, ordering, prefixes, and the
malformed inputs. `bench.lsr` holds `fn main(caps: Caps)` running the
benchmark below. The toolchain is `bin/laser`; `laser check`, `laser test`,
`laser fmt`, `laser build --target native`, `laser why <CODE>`, and
`laser query` are available. You may also compile the test-free library
natively with `laser test <pkg> --target native --emitter c`.

### Rust arm

A Cargo package `key_encoder` with no external dependencies. `src/lib.rs`
must export exactly:

```rust
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Value { Null, Bool(bool), Int(i64), String(String) }
pub fn encode(values: &[Value], out: &mut Vec<u8>);
pub fn decode(input: &[u8]) -> Option<Vec<Value>>;
```

Tests live in `src/lib.rs` (`#[cfg(test)]`) or `tests/`. `src/main.rs` runs
the benchmark below. Build with `cargo build --release`.

## Benchmark (both arms, identical)

Let `N = 8000`. Build the tuple of `3N` values in this order for `i` in
`0..N`: `Int(i * 7919 - 4000)`, then `String` of `(i mod 50)` copies of the
letter `a` where every seventh character (positions 6, 13, 20, …) is
replaced by a `\0` byte, then `Bool(i is even)` when `i mod 3 != 0` and
`Null` otherwise. Encode the whole tuple into one byte string, decode it,
check that the result equals the original tuple (fail loudly if not), and
print one line: the total number of encoded bytes. Nothing else is printed.

## Working conditions

You are the only author. Read the README, the examples, and
`std/prelude.lsr` (the library you have) as you need; you may not consult
anything outside this directory and you have no network. Stop when every
test passes and the benchmark prints its total (**green**); then spend one
bounded pass making the code idiomatic and fast (**done**). Keep the diary
exactly as `DIARY.md` asks, as you go, not afterwards.
