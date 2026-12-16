# Editing

At compiler 3214567e, run laser check on the following examples from
examples/exact3/text/engine/oracle/limits. Both errors were reproduced here.

* loan.lsrk

```
record TeBorrowed:
	body: Slice[u8]

fn te_length(row: TeBorrowed) -> u32:
	return row.body.len
```

```
[LSR0105] Error line 5:2 (76..95): unsupported K expression has no executable value
[LSR1001] Error line 1:1 (0..18): record `TeBorrowed` field `body` stores a second-class view type (violates Law 1/2)
```

ParagraphState::text and lines return borrows into the current generation.
An owner-scoped view that expires at the next edit would avoid a contiguous
Rust projection. Use IDs and lend the projected bytes for each call.

* request.lsrk

```
pub fn te_boundaries(text: Slice[u8], segment: fn(Slice[u8]) -> u32) -> u32:
	return segment(text)
```

```
[LSR0105] Error line 1:1 (0..76): function parameters require a private function. Export a wrapper with a concrete target
```

CountShapes, exclusions and BalancePolicy hold Rust callbacks chosen at
runtime. A named function parameter in private K only supports known targets.
Keep provider handles with the layout owner and expose requests to the adapter.

## Friction

A prefix of a mutable byte loan using dst.as_mut_slice().take(wanted)
produced LSR0105 (expected MutSlice[u8], found Slice[u8]) and LSR1003.
I wrote dst.as_mut_slice().take_mut(wanted). A diagnostic suggesting
take_mut for an edit argument would have saved a compile.

A profile owner method named `fn restart(...)` failed with
`native K build: reserved host method restart`. I used `fn checkpoint(...)`.
A list of reserved host method names at check time would help.

## Lending retained UTF-8 bytes

```
fn te_edit_view(s: Slice[u8]) -> u32:
	return s.len
owner Text:
	bytes: Arena[u8]=arena_new(0)
	fn add(b: u8) -> bool:
		return bytes.push(b)
	fn length() -> u32:
		return te_edit_view(bytes.as_slice())
```

`laser build bytes.lsrk --owner Text --lean --release --emit-abi bytes --static-lib libbytes.a`
printed `native K build: LSR1003 as_slice requires a local owner of type Arena[u8]`.
An initialized view for the duration of a method would let the cache owner
lend its text to te_edit_admit and te_edit_replace. A contiguous projection
remains necessary for ParagraphState::text and Prepared.

## The generated owner binding narrows UTF-8 loan lengths

The pinned Rust text/engine/src/edit/source.rs constructor receives a
&str. ParagraphState::new, with_items and text use native lengths.
The K profile and cache have the same issue. The lead's reproducer in
text/engine/oracle/limits/length.lsrk is sufficient.

```
owner LengthProbe:
	count: u32=0
	fn measure(text: Slice[u8]) -> u32:
		count=text.len
		return count
```

Build with `laser build length.lsrk --owner LengthProbe --lean --release --emit-abi lengths`.
The generated method and the actual edit bindings have this guard.

```rust
if arg_text.len() > i32::MAX as usize { return Err(Error::Bounds); }
```

The generated guard is intact. Source spans also have u32 endpoints.
The 64-bit Rust API accepts a larger domain. The binding needs access
to bounded pages, including a u64 base for the receipt, the incoming
item, each source piece and each cluster. A position can fall inside a
multibyte scalar across pages. The terminal boundary must still be legal.
This still blocks src/edit.rs. The updated styled source now accepts
byte pages and keeps native positions. Its arena row count has the
separate limit below. No giant allocation was attempted. The checks include high style IDs and shift
overflows but cannot establish full-domain equivalence.

## Provider ownership

The shared callbacks describe individual steps. The landed selection
group still owns the code driving LineJob::next and Prepared::balanced
in Rust. No native handle lends a prepared generation's typed tables
or publishes a contiguous borrowed &[Line]. The adapter must keep
Prepared alive, call its layout methods, and copy accepted output.
The exact missing entries, payloads and page requests are in the edit
group's NOTES.md. The partial rating includes those dependencies.

## Friction with separately staged owners

The native owner build reported
`native K build: K line 1419: imports require a native K project or a script entry`
when a sibling import was appended in the middle of the flattened unit.
I wrote `from "safety.lsrk" import TeRunSafety, TeSafetyWord, te_word_append, te_safety, te_safety_at`
in the real file and used the lead's fragment loader for the private
tail as well as the prefix. Direct project builds with private arena
helpers and owner methods in separate modules would remove this step.

## Update 7 requests by file

### text/engine/src/edit.rs (601 lines)

The missing compiler capability is a checked owner-scoped borrow that
lives until the next exclusive edit. In the group directory run

```sh
"$LASER" build repro/cache.lsrk --owner Paragraph --lean --release --emit-abi "$TMPDIR/cache" --static-lib "$TMPDIR/libcache.a"
```

Compiler 3214567e reports

```
native K build: K line 5: a borrowed slice cannot escape an owner method
```

The Rust interface returns &str and &[Line]. The adapter materializes
public text after each publication, and keeps typed Line projections.
A new view must expire on the next mutable operation, including an edit
whose immediate replacement survives a layout refusal. This request is
independent of the preparation and selection interfaces in NOTES.md.

### text/engine/src/edit/source.rs (179 lines)

The missing capability is an owner arena with paged, native-width
indices. The Rust piece vector and source positions are native-sized.
Build repro/pieces.lsrk with --owner Pieces and repro/slice.lsrk with
--owner LengthProbe using the same options. The generated owner library
and Rust binding contain these checks, respectively.

```c
if (a->len >= (uint32_t)INT32_MAX || !stride ||
    stride != laser_arena_stride(a->desc) || sz != stride) return NULL;
```

```rust
if arg_text.len() > i32::MAX as usize { return Err(Error::Bounds); }
```

A short byte loan can avoid the second check. It cannot append the
2,147,483,648th row. A style arena with one reserved default row
exhausts its input slots one item sooner. An owner that allocates independent
pages of rows would permit the whole original input domain. The limit
was verified in emitted code. No giant allocation was attempted.

## Mutation harness friction

The first fast owner sweep used the lead's precompiled observer.
A changed unit changed the host symbol suffix. The linker reported
`undefined reference to laser_host__ko11_TeEditCache_da21791b826eeaaa_method13`.
The original owner linked, masking the error in the positive control.
Discarded that sweep. Build each changed library with --dev and link
its own small observer with the generated binding. An ABI identity
derived from the method signatures would allow reuse across body edits.


## Friction with wide positions

The first wide splice helper used `edit out: Arena[TeEditExtent]`.
The compiler reported `native K build: K: invalid lowered Beam [LSR0002]
expected parameter name; found out`. The emitted helper now uses
`edit staged_spans: Arena[TeEditExtent]`. A reserved-name diagnostic
at the K parameter would avoid searching the joined Beam unit.
