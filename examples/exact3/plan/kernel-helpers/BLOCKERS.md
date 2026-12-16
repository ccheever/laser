# plan-kernel-helpers

## Remaining shared dependency

Both unfinished files are stopped by one capability: the
exact-kernel-style runtime in K. It is not a compiler limit. It is
another crate whose port is still partial, and this crate may only
vendor it unchanged. Declaring the StyleProps patch or the colour
interners here would fork kernel/style's types file. Rechecked after
merging port/exact3 at compiler 3214567e (update 7) on 2026-12-16.

| File | Reproducer | Lines held back |
| --- | --- | --- |
| bridge.rs | repro/bridge.lsrk | 176–217, 349–407, 565–567, 575–662, 777–783, 787–808, 811–815, 820–844, 847–856, 858–867, 870–949 and 988–1001: 365 of 1,037 (35.2%) |
| decorations.rs | repro/decorations.lsrk | 18–49 and 202–210: 41 of 327 (12.5%) |

The spans are inclusive function spans, an upper bound: 406 lines in
all. Each reproducer joins the real helper library, passes a
three-byte Height value and stops where the kernel's typed setter must
either commit the row or return its generated WrongKind error. Both
run in the main suite on every check.

What the adapter still calls, and where each piece stands in the
kernel/style lane (its coverage.csv at this merge):

| Call in oracle/adapter | Kernel file | Status there |
| --- | --- | --- |
| StyleProps::set_dynamic, clear, written | src/generated.rs (storage) | partial: "Rust holds typed payloads and relative rows" |
| theme::kinded, bind, bound, resolved, names | src/style/theme.rs (lengths) | partial |
| metrics::column | src/style/metrics.rs (lengths) | partial |
| profiled::declarations, parse_profiled | src/style/profiled.rs (colors) | partial |
| wide::parse_wide | src/style/wide.rs (colors) | partial |
| roles::parse_platform, install, column | src/style/roles.rs (roles) | partial |
| gradient::color_text | src/gradient.rs (gradients) | partial |

K already chooses each write, sorts names, advances the request cursor,
decides whether a setter refusal wins over a later invalid row, and
owns JSON, wire output, lazy lookup, the theme cache decisions and the
paint journal. The rest of the adapter converts K's answers into the
kernel-style and Motion Rust types that callers receive. When those
kernel files reach K, the adapter calls move into vendored K and both
rows can be raised.

Motion uses the default colour links. Other process-wide link
configurations have not been verified.

## History

The callback problem below was resolved with a K request tape.
Record arguments and imported record declarations now work in the
current compiler. The earlier attempts are retained as friction notes.

## Friction

* The Wasm linker requires the generated prefix. For a public K
  test_kh_grant, --wasm-export test_kh_grant gave
  "symbol exported via --export not found: test_kh_grant".
  Used --wasm-export laser_test_kh_grant. Prefer the public K name.
* The grant process parser needs paths, which needs gr_HEX from sha256.
  The partial join gave "unknown identifier `gr_HEX`". Included the
  unchanged SHA source. A named constant import would avoid the join.

## Open callbacks and scoped style dependencies

Rust head.rs has node, parent_of and host_block_definite Fn arguments.
The bridge passes a name resolver into exact_motion::Animations::resolve
and typeface::entry. A minimal K attempt with laser check gives

```
pub fn kh_callback(id: u32, parent: fn(u32) -> u32) -> u32:
	return parent(id)
```

```
callback.lsrk: K line 1: [LSR0005] expected type; found `fn`
```

K needs a typed synchronous callback loan. For head, use K requests
and replay from a transcript of replies, preserving calls and dropping
the entire private tape on exit. This trades time for a portable ABI.
No kernel-style implementation is available for the typed StyleProps,
scoped profile, platform and wide color interning or the kernel's thread
guards. The Motion parser gap was resolved in merge 57ddbe47c. Use K for the reachable
value and table logic. Expose remaining dependency work as partial.

## Friction continued

* The new fixed-width record import cannot pass an edit KhWalk between
  modules. A sibling type declaration would still leave the record-valued
  functions local. I joined sources and selected reachable vendor declarations.
  I would prefer an import that supports record loans in native and Wasm.
* A joined base 003 has two helpers named base_nibble. Kept the snapshots
  untouched and gave the private codec helper a unique name during the join.
  I would prefer private module scope in a joined build.
* Keeping the decoded paint text in a let before rewriting the color
  buffer produced LSR1003. The compiler holds the shared loan to block exit.
  For example, the shape of the conflict in atom_face_paint is

      let raw=d.tail(j[entry+6]).take(j[entry+7])
      let tag=kh_paint_color(p:,key:,saved:,s:raw,tuple:,edit color:color.as_mut_slice(),edit buf:)
      let end=kh_paint_wire(tag:,color:color.as_slice(),edit d:,pos:next)

  The build reported

      [LSR1003] aliasing conflict on `d`: cannot acquire Exclusive access while Shared lock (from 315468..315495) is active (Law 1)

  Kept start and len as integers and inlined the slice expression at each
  use. Would prefer loans that end at the last use of the let.
* Plan::structure initially used one function to scan pooled instructions,
  sort live strings and rewrite references. The build reported

      Lean certify gate failed on `dev` (2064 residual site(s)): function 357 failed Lean cutpoint check

  Extracted kh_struct_code and kh_struct_order, leaving the same bounds
  on the loops. Would prefer a source position for the failing cutpoint.
  No gate disabled. No reduced case yet for this particular layout.

## Kernel and Motion boundaries after the shared merge

kernel/style now has portable ratio, position and viewport functions.
Its typed dynamic setter, platform role scopes and wide color tables
remain unavailable in K. The adapter holds the original thread bindings,
theme handles, the active metric column and StyleProps patch, including dynamic
setter errors. The portable color parser handles sRGB, light/dark and
role names. Platform, profile and wide-gamut interning need the actual
session. Overrides for colors installed by an external session are incomplete.

The shared build now generates setter source, but it does not supply
a K runtime implementation of StyleProps::set_dynamic. Its coverage
still records style/roles.rs, style/theme.rs, style/profiled.rs and
style/wide.rs as untouched. These are dependency gaps. No compiler error
is claimed for them.

Motion now has a K keyframe parser. Its usual native grammar is linked
and accepts sRGB values. The host can also enable wide colors. This
helper adapter uses the default link flags because the Rust process
does not export the state of the two links. Frame parse results and
the lazy cache are K-owned. The adapter holds Arc handles and projects
K cells back into the typed animation list.

## Reduced loan example on compiler 378c10b8

This smaller case reproduces the paint writer issue with laser check.

```
pub fn kh_loan(edit d: Slice[u8]) -> u32:
	let raw=d.tail(0)
	let n=raw.len
	if n>0: d[0]=0
	return n
```

```
[LSR1003] Error line 4:2 (77..91): aliasing conflict on `d`: cannot acquire Exclusive access while Shared lock (from 57..69) is active (Law 1)
```

Rust ends the shared borrow after the length read. In K a smaller block
or inlining the temporary slice is sufficient. The latest schema merge
also removed two of the dependencies mentioned above. K reads the host
column's metric text itself and writes non-system role fallback pairs.
The outstanding color issues concern scoped overrides, platform and
wide or profiled colors.

## Friction on the updated compiler

Compiler 2f0700f0 now supports record arguments and target builds across
modules. The earlier import limitation is historical. The helper harness
still joins declarations to select the reachable parts of the vendored
crates, scope Motion's color dependency and isolate seeded mutations.

The first run with Motion failed to build the full Wasm suite.

```
error: wasm32 Lean certify gate failed (6468/10711 sites Lean-certified)
```

I isolated the nine animation tests. Moving the comparison of the
individual frame values into its own function exposed this diagnostic
on the new compiler.

```
error: wasm32 Lean certify gate failed (1099/1920 sites Lean-certified)
suite.test_kh_frames_0 (function 216), declared on K line 3122: Lean cutpoint check failed. Function not proved. See the loop on K line 3137.
```

The loop was a two-pass lazy-cache test, not the parser. I wanted to
write one loop around lookup, parse on pass zero, and compare. Instead
the witness writes out the first and second read separately. The same
buffers carry the parsed cells and state across both reads. Both checks
run. The standalone nine-test Wasm suite now passes. No smaller example
is known. The replay uses a 1 MiB Wasm stack for Motion's 13,056 f64
cells and its helper frames.

## Shared Motion colour math (audit finding 4)

vendor/motion/vendor/color/math.lsrk and trig.lsrk define colour_pow,
exp, log, cbrt, atan, atan2 and sincos as the colour port's own
reductions of libm 0.2.16, not calls into examples/exact3/base/libm/.
They are byte-identical to examples/exact3/motion/vendor/color, which
is where this crate's copy comes from, and the rule here is to vendor
shared code unchanged. They are reached only for linked wide colours.
This crate's Rust process never links them, and the audit's 4,000
wide and color-mix keyframes were refused alike by Rust and K. The
switch to base/libm belongs to the colour and Motion lanes. When their
copy changes, this crate takes it unchanged.

## Friction on compilers 91ed8193, 335a4d45 and 3214567e

* A helper that returns a slice of its argument is refused:

      fn kh_key_text(j: Slice[u32], d: Slice[u8], a: u32) -> Slice[u8]:
      	return d.tail(j[a+4]).take(j[a+5])

  gives LSR1002 (a function cannot return a slice view without a
  `project` root). The JSON key merge sort needed two keys at once, so
  kh_key_cmp takes both node indices and compares inside one function.
  I would prefer a returned view tied to its argument's loan. The same
  reproducer still gives LSR1002 on 335a4d45 and 3214567e.

## Slice lengths are u32 (audit question 4)

K slices carry a u32 length, so every buffer the adapter passes to K
holds at most u32::MAX entries. The adapter's `grow` doubles a buffer
up to that cap and then panics with "K scratch would pass u32::MAX
entries"; `room` caps the first size. The head walk no longer needs
one large tape: the adapter passes the roots header and then only
replies K has not read, and K keeps its state in `q`. So the limits
that remain are:

* a single node reply, a decorations or style document, or a plan
  buffer of 4 GiB or more cannot be passed to K at all, where Rust
  would read it;
* a walk whose live state (pending stack, hidden set and its index)
  needs more than u32::MAX words of `q` stops with the panic above.

Minimal reproducer (not run here: it needs over 4 GiB of memory):

    // oracle/adapter, any K entry point taking text
    let text = "[".repeat(1 << 32);
    exact_plan_kernel_helpers::decorations::decode(&text);
    // Rust: Err("recursion limit exceeded at line 1 column 128")
    // K: the generated binding's u32::try_from(s.len()) answers
    // Err(LaserError::OverflowTrap) and the adapter panics on it

This is a property of K's slice type, not of this crate. A
`Slice[T]` with a u64 length, or a K entry point that reads a host
buffer in parts, would lift it.

## Friction on 3214567e (the resumable head walk)

* `out` is reserved: `let out=...` gives LSR0002. Renamed `to`.
* A call used as a statement must return unit, so every resumable
  helper that returns a status is called as `let _=f(...)`.
* A function named `kh_size` in head.lsrk clashed with another file's
  declaration once joined; the join has one namespace, so the helper
  became `kh_tsize`.
