# Flow group on compiler 3214567e

## One primary capability per unfinished file

The line count is the weight of the file that cannot be promoted.
The lead inventory and brief both count physical lines.

| File | Lines | Missing capability | Minimal program |
| --- | ---: | --- | --- |
| text/engine/src/items.rs | 787 | A session loan of the live typed prefix that prevents mutation or destruction until the Rust borrow ends | [loan.lsrk](repro/loan.lsrk) |
| text/engine/src/whitespace.rs | 343 | Transfer ownership of initialized UTF-8 from a K owner to the Rust Cow and layout paragraph without copying, with a supported release operation | [owned.lsrk](repro/owned.lsrk) |

The same programs live in the flow group's repro directory. Run in a
scratch copy after loading the lane environment.

```
"$LASER" build loan.lsrk --owner Text --lean --release --emit-abi loan
native K build: K line 2: a borrowed slice cannot escape an owner method
"$LASER" build owned.lsrk --owner Text --lean --release --emit-abi owned
native K build: K line 7: expected an initialized owner field
```

The second probe tries returning an arena directly. The diagnostic is
for that spelling. It does not establish that the arena would be
layout-compatible with String. A move would need allocation metadata,
unique ownership and a matching deallocator. Borrowed Cow still points
at the input. Rust wraps the owned result, constructs ShapeParagraph
and supplies the executor for checkpoint().await.

## Friction

* K now stores box details and alignment words once, with one Rust
  projection remaining for Items::items, Items::text and Flow::atomic.
  I wrote edit destinations and copied prefixes. I want an owner method
  returning a checked immutable prefix valid until the next mutation.
  A public mutable Vec in Flow can also bypass K invalidation. The lead
  needs a shared accessor or write-back convention for these fields.
* AuthoredPercentage has private decimal coefficient and exponent
  words. I used a tag with a short-lived Rust value during projection.
  I want a lossless layout export for the two coefficient words and
  exponent. Reconstructing from fraction() can change the decimal.
* I used a page ID and count followed by acknowledgement and a Rust
  iterator over the single projection. I want the layout owner to
  take the typed hold until actual destruction. The generic probe
  `"$LASER" check generic.lsrk` reports
  `generic.lsrk: K line 1: expected fn or pub fn`.
* I used te_flow_raw_plan flags and projected sparse keys for lookups.
  Checked read-only loans would remove the transient vector for a
  search over a mutable public Flow.
* The native owner binding still checks the loan length at i32::MAX.
  `"$LASER" build length.lsrk --owner LengthProbe --lean --release --emit-abi out`
  generated the following Rust in out/length.rs.

```
if arg_text.len() > i32::MAX as usize { return Err(Error::Bounds); }
```

  I wrote a windowed K normal-collapse operation with 64-bit cursors.
  Collection now retains wide source and style positions separately,
  with checked overflow and release wrapping tested independently of
  debug assertions. The item byte arena, shared byte positions and
  one-shot layout publication still limit giant paragraphs. I want
  segmented native storage and publication over the Rust usize domain.
  Both 2 GiB normal-collapse comparisons passed, including the second
  pass for dirty text. These checks do not exercise a 2 GiB paragraph.
* Two historical mutations stopped advancing. I used both a native
  timeout and an outer command limit. One wall limit over the three
  test arms would simplify the driver.
* A lost pending charge was invisible to a synchronous executor. The
  witness now observes both the unscheduled first poll and the scheduled
  step counter before resumption.
* For a zero-length mutable loan I used the generated Rust binding
  with an empty destination. I wanted a zero-length mutable subrange
  of a fixed K array to test the exact end of the item byte arena.
* To keep the source and style columns after dropping paragraph scratch,
  I used a second session and a seven-word page. I want to transfer the
  checked column arena between owners with a single move.
* Mutating an owner changes the native symbol hash. I compared generated
  bindings, restored only the module identifier for the fixed driver
  and rebuilt the archive index. An explicit stable ABI name for test
  links would allow direct reuse of this driver.
