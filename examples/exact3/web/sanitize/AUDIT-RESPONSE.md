# Response to the audit of 2026-12-15

The audit (`AUDIT.md` in the lane root, revision `513a16a27`) found the
group VERIFIED WITH GAPS, with two findings. Both are closed for the K
this group owns. One part of F1 lives in the contract types K and stays
open there, and the check reports it on every run.

## F1: inputs of 2^32 bytes or more panicked where Rust answers

**Cause.** A K slice has a `u32` length. The generated binding returned
`OverflowTrap` for a longer `&str`, and the adapter unwrapped it.

**First the failing input.** Commit `8630b4830` added `oracle/wide.rs`.
With `"a".repeat(2^32+1)`, `admit_dynamic_svg_tag` and
`admit_dynamic_css_value` panicked at `oracle/adapter/mod.rs:163` and
`:189` (`OverflowTrap`), as the auditor reported.

**Change.** K now reads any length (README, "Parts" and "Heads").

- `web_escape_inline_script_part`, `web_escape_inline_style_part`,
  `web_wrap_fragment_href_part` and `web_admit_dynamic_svg_value_part`
  take the text in parts with a state loan. K decides where each part
  ends: before an incomplete scalar, before a `<` whose seven-byte
  lookahead is not yet lent, and before the bytes where a hook may
  begin. It carries the `-` run, the hook count, the last eleven
  compacted bytes and the bytes of a possible local reference. The
  adapter lends parts of 2^28 bytes and writes each result after the
  last, so output over 4 GiB is no longer a limit either.
- `*_head` exports for tags, IDs, attribute names, MathML names and
  CSS values take the first bytes and a `u64` length. K accepts a head
  only for a value of 2^32 bytes or more, and refuses it where Rust's
  answer depends only on the length.
- The one-shot exports call the same functions, so the 1,685 vectors
  cover the shared code.

**Checks that cover it.**

- `oracle/wide.rs` compares the adapter with Rust on one text of
  2^32 + 64 bytes. It covers 14 calls: every head form, the SVG value
  admitted and then refused by a `:` appended after 2^32, both
  escapers, and the hook writer with the hook across 2^32. `</StYle`,
  `-->`, U+2028, `<!--` and a four-byte scalar each sit across a 2^28
  part boundary.
- The 1M generated differential also runs the escapers, the hook
  writer and the SVG attribute through parts of 32, 33, 38, 47 and 64
  bytes. That run found one defect in the new code: the hook writer
  could hold back a tail that began inside a scalar. It is fixed, with
  a K case that fails without the fix.
- The K replay runs every escape, hook and SVG value vector in parts of
  32 and 38 bytes. Six private K cases (`test_web_sanitize_cut`,
  `_script_parts`, `_style_parts`, `_hook_parts`, `_heads`,
  `_value_parts`) put a test on each side of each new boundary: 31 and
  32 bytes, 2^32 - 1 and 2^32, the seventh lookahead byte, the
  nineteenth byte before a part's end, 70 and 71 reference bytes.
- Nine targeted faults on the new lines join the 23 earlier ones
  (`oracle/audit.py`), and all 32 are refused. The full kmutate sweep
  of the new file refused 924 of 965 faults; each of the 41 survivors
  has an equivalence argument in `mutation-survivors.tsv`. The first
  sweep (58 survivors) found the gaps in the new code. They were
  empty last parts that carry state, continuation bytes at the hook's
  held-back tail, a DEL run, the kept-count saturation and a bare `:`.
  `test_web_sanitize_part_edges` now refuses each of them. The hook's
  `at<stop` guards and a shift test were redundant and are gone.

**Open, owned by contract types.** The URL reexports and the custom
scheme lists go through `ct_*` exports that lend one `u32` slice.
`admit_url_scheme` on a URL of 2^32 bytes or more, and a custom scheme
list or pattern of that size, still panic. `wide.rs` records the
first case as `contract_url_panics` in evidence.json. BLOCKERS.md
names the change contract types would need. This group cannot edit
that K or its vendored copy.

## F2: an adapter returning the Rust answer passed the check

**First the failing input.** Commit `8630b4830` made the check build
the auditor's seed A1, Rust's `escape_inline_style` body pasted into
the adapter, and require a refusal. The check failed, as the auditor
reported.

**Change.** `integration.py` builds a second, poisoned binding crate
(`--cfg poison`). Each generated K call in it first checks a flag and
fails while the flag is set. The differential links that crate. On
every 16th of the million generated inputs, it calls all 18 adapter
entries with the flag set and requires each to panic. An entry that
answers did not take its answer from K.

**Checks that cover it.** `differential.py` refuses:

- seed A1;
- each of the 18 entries made to return early (`SKIP_ENTRY`);
- each of the 18 made to return the Rust answer (`RUST_ENTRY`).

That is 37 seeds, and each must fail with an assertion. The unchanged
adapter must pass. evidence.json lists the refused seeds and the
number of poisoned calls refused.

## The rest of the steering

- **Merge.** `origin/port/exact3` is merged through `b6a8643bd7`. The
  whole check ran on compiler `335a4d45` (`$K_PIN`, update 6) and
  Rust 1.100.1, and evidence.json records both. The native stages also
  passed under `91ed8193`.
- **Lane paths.** `check.sh` and every script it calls take tools and
  trees from the environment. The kmutate command no longer sources a
  lane file.
- **Vendored base.** All five vendored base files equal snapshot 006,
  the newest. `$KPORT/STALE-BASE.tsv` lists nothing for this directory.
- **Mutation sweep.** `mutation-survivors.tsv` gives the reason for
  each survivor of the full sweep on the new file.
- **K without Rust.** `./check.sh k` passes with `RUST_TREE` unset. It
  covers Lean, the three-arm replay, Wasm and the targeted faults.
- **Rung 3.** The rows are unchanged. The linked run fails the same 129
  tests as stock Rust, at the same locations (evidence.json, `rung3`).
