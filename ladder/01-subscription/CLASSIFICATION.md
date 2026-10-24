# Stored-borrow classification, copy budgets, and symptom counts: rung 1

Status: Draft. Date: 2026-10-23. Author: reader agent, for the rung-1 lane.
The four reference modules are the ones [LLP 0008 §6.1](../../llp/0008-improvement-loop.rfc.md#61-reference-tasks-the-score)
names, as they exist in this worktree. The incumbent sources (snapback4
`client.ts`, `key.rs`, exact2 `app.ts`, `lexer.rs`) were not read, so every
statement about incumbent parity is [inferred].

Sources read: `llp/0001.018-laser-v0-implementation.spec.md` §1.2, §7.0, §7.1;
`llp/0008-improvement-loop.rfc.md` §6.1; `examples/subscription/client.lsr`
(S); `examples/key_encoder/codec.lsr` (K); `ladder/00-baseline/laser/codec.lsr`
(B); `examples/data_module/data.lsr` (D). Query facts come from
`./target/release/laser query storage|access <file:fn>`, run on every function
and method in the four files.

Scope notes:
- [observed] §7.0 classifies `key.rs`, `lexer.rs`, and the Rust-shaped slice, recording for each stored
  reference, `dyn` site, and lifetime parameter its Laser form, the copies that form makes, and the
  failure it produces when the rewrite does not apply (0001.018:981-988). This document applies the
  same columns to the four Laser modules, as LLP 0008 §6.1 requires (0008:425-427).
- [observed] The forms that §7.0 lists are: index plus owner, owned buffer, region result `@r`,
  `Handle<R>`, borrowed callback lending a view, and scoped aggregate (0001.018:985-986). Managed
  object handles are not on that list. The subscription client is object-default, so most of its
  relationships use a form outside §7.0's list. They are marked "object handle".
- [observed] §7.1 asks for the subscription slice to be written twice, object-default and
  value-default (0001.018:1008). Only the object-default version exists (S).
- [observed] `query storage` reports `"measured_bytes": null` for every function queried, so none
  of these budgets comes from a measured incumbent count, which §7.0 asks for (0001.018:988-989).
  Each budget proposed here is a hand count.
- [observed] The queries accept functions and `Type.method`, such as
  `client.lsr:PendingGuard.close`. They reject type names (`client.lsr:Watch` returns
  `no function matches`) and item ids. Field-level storage is therefore read from the source.

Counting rules used throughout:
- [inferred] A copy is a read that duplicates an existing collection or string. A fresh
  construction (a record literal, a `push` of a new item, string interpolation, serialization) is
  not a copy.
- [inferred] A site is counted only when `query storage` reports an allocation there, or when the
  source copies explicitly (`to_list`, `from_list`, `to_bytes`, `clone`, a rebuild loop). A
  default-mode `string` or `bytes` that `query access` reports as `"access":"copy"` is not counted;
  it is listed in §4 as undecided. The query reports `"copy"` for every default-mode parameter,
  including `i53` and object handles, so the label does not establish a physical copy.
- [inferred] `string.from_utf8` is never reported as an allocation (S:292, K:112, D:94 are absent
  from the storage output). It is treated as validation, not a copy.
- [inferred] Alternative arms of one `match` count as one site.
- [inferred] The allowance is one site per module, for one named boundary conversion.

## 1. Stored-borrow classification

Column key: **Form (§7.0)** is the Laser form in §7.0's terms. **Expressed as** is what the code
uses. **Fit** is either *natural*, meaning it matches the relationship's shape, or *workaround*.

### 1.1 Subscription client (S)

| # | Place (S:line) | Relationship | Form (§7.0) | Expressed as | Copies | Failure if rewrite does not apply | Fit |
|---|---|---|---|---|---|---|---|
| 1 | `Client.state` (63) | client owns mutable state | none (object-default) | object handle | 0 | n/a | natural [inferred] |
| 2 | `Client.scope` (64) | client holds its task scope | `Handle<R>` | `Handle<Scope>` | 0 | n/a | natural [observed: 64, access `create_client` scope `Handle<Scope>`] |
| 3 | `Client.http`, `Client.clock` (65-66) | retained capabilities | resource / capability | object fields | 0 | n/a | natural [inferred] |
| 4 | `ClientState.watches` (56) | query → shared watch | none (object-default) | `Map<string, Watch>` of object handles | 0 on lookup [observed: access `observe` loan `view client.state.watches get`] | n/a | natural [inferred] |
| 5 | `ClientState.pending` + `PendingGuard.generation` (57, 100-106) | guard → its pending entry | index plus its owner | owner handle `client` plus a key (`generation`), found by linear scan (112-119) | 0 | n/a | workaround [inferred]: the guard holds a key and searches for the entry, where a reference to the entry would do |
| 6 | `Watch.listeners` (50) | watch → registrations | none (object-default) | `List<Registration>` of object handles | 0 | n/a | natural for storage. Removal is a workaround [inferred]: closed registrations stay as tombstones (`open`/`detached`, 41-42), and the list is dropped only with the whole watch (161-166) |
| 7 | `Registration.on_change` (40) | retained callback (`dyn` site) | borrowed callback that lends a view (receives `Frozen<List<Row>>`) | `fn(Frozen<List<Row>>) ! {io}` field | 0 [observed: access `deliver` rows `Frozen<List<Row>>` copy/managed/frozen] | n/a | storage natural. Release is a workaround [observed: 143 overwrites the field with a no-op closure to drop captures, citing 147] |
| 8 | `Listener.on_change` (34) | caller's callback (`dyn` site) | same as 7 | `fn` field in an object | 0 | n/a | natural [inferred] |
| 9 | `Subscription` {client, watch, registration, task} (70-78) | handle → everything close must reach | resource holding handles | `resource` with object-handle fields plus `Task<()>` | 0 | n/a | natural [inferred] |
| 10 | `RegistrationGuard` (82-89) | task-local cleanup → same three objects | resource holding handles | duplicates #9's handles. Both paths call `detach`, guarded by `detached` (150-153) | 0 | n/a | natural [inferred]. The duplicate-close guard is a consequence of two owners of one cleanup |
| 11 | spawned closure (246-280) | task retains client, http, registration, watch | none (object-default) | escaping closure capturing four handles | 0 [observed: access `observe` closure 246:33 `escaping true`, captures all `copy` of object/handle types] | n/a | natural [inferred]. The rebinding `let http = client.http` (245) is unexplained (§4) |
| 12 | `decode(...) -> Message @scratch` (291, 265-275) | decoded message borrows a scratch region | region result `@r` | `region scratch` plus `promote` | `promote` 1 (269), `Frozen.new` 1 (271) | promote omitted: the result cannot outlive `scratch` (diagnostic code not observed) | natural [observed: storage `observe` regions `scratch` 265:13, promotions 269:34] |
| 13 | `deliver` snapshot (207-210) | delivery list independent of `watch.listeners` | owned buffer | fresh `List<Registration>` filled by `push` | 1 list of handles per update | n/a | natural [observed: @ref at 204 "callbacks cannot invalidate the delivery list"] |

[observed] Lifetime parameters: one, `@scratch` (S:291). [observed] `dyn` sites: two `fn` fields (S:34, S:40), plus the escaping closures at S:143, S:246, and S:337. [observed] There are no stored views: every access-query view is a loan on a parameter or call argument.

### 1.2 Key encoder, examples (K) and baseline (B)

The two files are structurally identical. Only line numbers differ (K / B).

| # | Place | Relationship | Form (§7.0) | Expressed as | Copies | Failure if rewrite does not apply | Fit |
|---|---|---|---|---|---|---|---|
| 1 | `values: []Value` (K:13 / B:11) | encoder reads caller's values | borrowed view | view parameter | 0 [observed: access `encode` values `view`] | storing it: `E_VIEW_STORED` [observed in name only, 0008:425] | natural |
| 2 | `inout out: List<u8>` (K:13 / B:11) | encoder appends to caller's buffer | owned buffer, lent `inout` | `inout` parameter | 0 [observed: access `encode` out `inout reservation`] | n/a | natural |
| 3 | `input: []u8` + `offset`/`pos` (K:53,55 / B:48,50) | cursor into caller's buffer | index plus its owner (local, not stored) | view parameter + `size` cursor | 0 [observed: access `decode` input `view`, loans `view input len`] | n/a | natural [inferred: a byte decoder indexes in Rust too] |
| 4 | `raw: List<u8>` (K:86 / B:83) | unescaped string bytes | owned buffer | local list, then `bytes.from_list` → `string.from_utf8` | 1 (`from_list`, K:112 / B:108) | n/a | natural buffer. The handoff copies [observed: storage `decode` alloc `from_list`] |
| 5 | `Value.String(s)` bound from a `[]Value` element (K:37 / B:32) | encoder reads a string inside the view | borrowed view (expected) | pattern binding | undecided (§4) | n/a | undecided |
| 6 | `s.bytes().to_list()` (K:39 / B:34) | iterate a string's bytes | borrowed view (expected) | copy to `List<u8>` | 1 [observed: storage `encode` alloc `to_list`. `bytes` is not listed] | n/a | workaround [inferred] |

[observed] There are no stored references, `dyn` sites, or lifetime parameters in K or B.

### 1.3 Data module (D)

| # | Place | Relationship | Form (§7.0) | Expressed as | Copies | Failure if rewrite does not apply | Fit |
|---|---|---|---|---|---|---|---|
| 1 | `store: Store` (27-29, 55) | request → API base path | value | value type passed by value | undecided (string field) | n/a | natural [inferred] |
| 2 | `uses net` (55-56) | ambient network authority | `Handle<R>` / capability | `provide`/`uses` capability, client made per call | 0 | n/a | natural [observed: 55] |
| 3 | `own args: List<Value>` + `args.get(0)` (55, 59) | JS seam arguments | owned buffer, read by position | owned list, view loan on `get` | 0 [observed: access `answer` loan `view args get`] | n/a | natural (positional seam protocol) [inferred] |
| 4 | `response.body` → `parse` (77, 81) | decoded body | owned buffer | `bytes` passed by value | undecided (§4) | n/a | undecided |
| 5 | `ArticleCard`/`ArticleEdit` (21, 24) | projections of `Article` | value | generated nominal projections | n/a (declarations) | n/a | natural [observed: @ref 18] |
| 6 | `out` + `as_bytes(buf: []u8)` (92-94, 105-107) | serialized buffer → bytes | owned buffer lent as view | helper whose only job is coercing `List<u8>` to `[]u8` before calling `to_bytes` | 1 (`to_bytes`, 106) [observed: storage `as_bytes` alloc `to_bytes`] | n/a | workaround [inferred: K:112 shows `bytes.from_list` exists] |

[observed] There are no stored references, `dyn` sites, or lifetime parameters in D.

## 2. Copy budgets

Classes: **req** means required by the semantics, or performed at incumbent parity. **inc** means
incidental to the value-copy rule or the library surface. **avoid** means avoidable with an
existing construct shown in these files. Budget = req sites + 1 allowance.

### 2.1 Subscription client (S)

| Site | Copy | Class | Basis |
|---|---|---|---|
| S:207-210 | snapshot of `watch.listeners` into `delivery` | req | [observed] @ref S:204. [observed] storage `deliver` alloc `push` 209:5 |
| S:269 | `promote(message)` out of `scratch` | req | [observed] storage `observe` promotions 269:34 |
| S:271 | `Frozen.new(retained.rows)` | inc (allowance) | [observed] storage alloc `new` 271:30. [inferred] a second copy of rows just promoted |
| S:299 | `text.split("\n")` into line strings | req | [observed] alloc `split` 299:15. [inferred] the incumbent splits too |
| S:317→329 | `after_prefix` slice for a row key | req | [observed] alloc `slice` 329:20. [inferred] `Row.key` is stored, so one copy is needed |
| S:303→329 | `after_prefix` slice for the `seq=` header | inc | [inferred] the slice exists only to call `parse_i53` and is discarded |

Budget: 4 req + 1 allowance (S:271, the promote-then-freeze handoff) = **5**.
Counted: 6 sites, 1 above budget (S:303→329).

### 2.2 Key encoder, examples (K)

| Site | Copy | Class | Basis |
|---|---|---|---|
| K:86-107 | build `raw` while unescaping | req | [inferred] escapes make the stored bytes differ from the input |
| K:112 | `bytes.from_list(raw)` | inc (allowance) | [observed] storage `decode` alloc `from_list` 112:43. [inferred] `raw` is dead afterwards |
| K:39 | `s.bytes().to_list()` | inc | [observed] storage `encode` alloc `to_list` 39:21. [inferred] the list exists only to be iterated |

Budget: 1 req + 1 allowance (K:112, the list-to-bytes handoff) = **2**. Counted: 3, 1 above budget (K:39).

### 2.3 Key encoder, baseline (B)

| Site | Copy | Class | Basis |
|---|---|---|---|
| B:83-104 | build `raw` | req | as K:86-107 |
| B:108 | `bytes.from_list(raw)` | inc (allowance) | [observed] storage `decode` alloc `from_list` 108:32 |
| B:34 | `s.bytes().to_list()` | inc | [observed] storage `encode` alloc `to_list` 34:18 |

Budget: **2**. Counted: 3, 1 above budget (B:34). [observed] The list literals at B:49 and B:83 are
reported as allocations. They are constructions, not copies.

### 2.4 Data module (D)

| Site | Copy | Class | Basis |
|---|---|---|---|
| D:83 / D:84 | `json.decode<ArticleCard>` / `<List<ArticleCard>>` | req | [observed] alloc `decode` 83:35, 84:36. [inferred] parse plus projection |
| D:83 / D:84 | `json.to_value(...)` typed → `Value` | inc (allowance) | [observed] alloc `to_value` 83:21, 84:22. [inferred] needed because the seam returns `Value` (D:55, D:81) |
| D:106 | `buf.to_bytes()` | inc | [observed] storage `as_bytes` alloc `to_bytes` 106:3 |

Budget: 1 req + 1 allowance (D:83/84 `to_value`, the seam conversion) = **2**. Counted: 3, 1 above
budget (D:106). [observed] D:65 (interpolation) and D:93 (`json.print`) are constructions and are
not counted.

## 3. Expressiveness symptom count (LLP 0008 §6.1)

[observed] Classes marked † need the denominator that this document supplies. They are counted only
now that the budget and classification exist (0008:422-427). Until a human ratifies the budgets in
§2, they stay provisional. [observed] No module has a designed stored view (`E_VIEW_STORED`), so
the index-plumbing exclusion of 0008:424-425 removes nothing.

| Module | Copy above budget † | Index plumbing † | Rule workaround | Trusted adapter | `unsafe` | Total |
|---|---|---|---|---|---|---|
| S | 1 | 1 | 3 | 0 | 0 | 5 |
| K | 1 | 0 | 0 | 0 | 0 | 1 |
| B | 1 | 0 | 0 | 0 | 0 | 1 |
| D | 1 | 0 | 2 | 0 | 0 | 3 |

Symptoms:
- S:303 † copy above budget. `after_prefix` allocates a slice of the `seq=` line only so it can be
  parsed, and then discards it. [observed alloc 329:20, inferred purpose]
- S:112-119 † index plumbing. `PendingGuard.close` finds its own pending entry by scanning
  `client.state.pending` for a `generation` key instead of holding a reference to the entry.
  [observed]
- S:143 workaround. `Registration.close` releases the retained callback's captures by overwriting
  `on_change` with a no-op closure, because the field cannot be emptied. [observed code; inferred
  cause]
- S:150-166 workaround. Closed registrations are never removed from `watch.listeners`. They stay as
  `open`/`detached` tombstones until the whole watch is dropped from the map. [observed code;
  inferred cause: no identity-based removal]
- S:327-330 workaround. Dropping a 4-byte ASCII prefix takes a string → bytes → slice → string
  round trip with `.unwrap()` on re-validation. [observed code; inferred: no string slice in the
  surface used]
- K:39 † copy above budget. `s.bytes().to_list()` copies the string's bytes into a list only to
  iterate them. [observed alloc 39:21]
- B:34 † copy above budget. This is the same `to_list` copy as K:39. [observed alloc 34:18]
- D:106 † copy above budget. `to_bytes` copies the serialized buffer before UTF-8 validation.
  [observed alloc 106:3]
- D:105-107 workaround. The `as_bytes` helper exists only to coerce `List<u8>` into the view type
  `[]u8` at a call boundary, so that `to_bytes` is reachable. [observed code; inferred cause]
- D:94-99 workaround. UTF-8 validation of output that `json.print` just wrote has to be handled as
  fallible, and the impossible error is reported as `DataError.Arguments`. [observed code; inferred
  impossibility]

Not counted: [observed] the `as u8` / `as i64` literal casts at B:25, B:28, B:36, B:62, and
elsewhere. K:41 compares `byte == 0` without a cast, so the casts are authoring noise in the
baseline, not a current-toolchain symptom [inferred].

### 3.1 Recount on the 2026-10-23 evening toolchain (after Builds 1–3)

[observed] Probed with `laser test` on main at 9042d31 (probe package in the
session's scratch; one test per symptom asking for the direct form):

| Symptom | Direct form tried | Result | Count |
|---|---|---|---|
| K:39, B:34 copy (`s.bytes().to_list()` to iterate) | `for b in s.bytes()` | refused, `expected iterable, found bytes`; `for b in s.bytes().view()` passes, removing the list copy but not the `bytes()` copy | still 1 each, reduced |
| S:327-330 workaround (prefix drop by round trip) | `line.strip_prefix("seq=")`, `line.slice(4, 6)` | refused, `string has no method strip_prefix` / `slice` | still 1 |
| D:105-107 workaround (`as_bytes` helper to reach `[]u8`) | pass a `List<u8>` to a `[]u8` parameter directly | passes | **cured**: the helper is now unnecessary |
| D:106 copy, S:303 copy, S:112-119 plumbing, S:143, S:150-166 | not probed (no landed change targets them) | — | unchanged |

Totals after the recount: S 5, K 1, B 1, D 2 (was 3). [inferred] Two
bounded library candidates fall out, for the next bounded lane rather than a
panel: iterate a string's bytes without copying (make `bytes` or a
string-byte view iterable), and a string prefix/slice operation that
returns a view, which would cure K:39, B:34, and S:327-330 together. The D
cure came from the Q2/parser-native work's receiver materialization rules,
not from a change aimed at it; the recount, not the change record, is what
catches that.

### 3.2 Recount after P58 (string views and substrings) — 2026-10-23, late

[observed] The bounded lane landed `string.view`, iterable `bytes`/`[]u8`,
`strip_prefix`/`strip_suffix` and `string.slice` (LLP 0007 P58) and
rewrote the three sites to the direct form: K:39 and B:34 iterate
`s.view()` (no copy), S:327-330 uses `strip_prefix` (no round trip, no
`unwrap` on re-validation). Their tests pass unchanged on Pilot and both
native emitters. The probe package of §3.1 now passes the K:39 and S:327
direct forms on main.

Totals after this recount: S 4 (was 5), K 0 (was 1), B 0 (was 1), D 2.
Remaining: S:303 copy, S:112-119 index plumbing, S:143 and S:150-166
workarounds (identity-based removal), D:106 copy, D:94-99 workaround. None
of these has a landed change aimed at it; S:112-119 and S:150-166 are the
same gap (no way to hold or remove by identity) and are the next
expressiveness candidate for a panel when a target-shaped program (the
subscription rung's successor) exercises it.

## 4. Not decided by reading, and what would decide it

1. Whether default-mode `string`/`bytes` parameters and duplications copy physically (S:92 `origin`,
   S:237-238 `query` used as both field and map key, S:291 `body`, S:327 `text`, D:55/D:81 `source`,
   D:77/D:81 `body`). The access query says `"copy"` for every default parameter, and
   `measured_bytes` is null. **Decide by** an allocation-counting run (Pilot `--records`, or a
   native build with an allocator counter) of the S and D tests. If any of these copy, S and D gain
   copy sites.
2. Whether `string.from_utf8` copies (S:292, S:329, K:112, D:94). It is absent from storage
   output. **Decide by** the same allocation count. If it copies, K's allowance is exceeded at K:112
   and S:329 gains an incidental copy.
3. Whether `Frozen.new` at S:271 freezes in place or copies, and whether `scratch.new(Message {seq,
   rows})` at S:323 copies `rows` into the region (both are reported only as alloc-declared calls).
   **Decide by** an allocation count around one `apply_update`. If both copy, rows travel heap →
   region → heap → frozen.
4. Whether `values()` at S:194 materializes a list. Access reports a `view` loan while storage
   reports an alloc-declared call. **Decide by** allocation count, or by its declared signature.
5. Whether `for x in list` over an object's list field (S:156, S:162, S:195, S:208) reads through a
   view or copies under the value-copy rule. If it copies, the explicit snapshot at S:207-210
   duplicates one the language already makes. **Decide by** an allocation count on `deliver`.
6. Whether pattern bindings from a view copy (K:37 `Value.String(s)`, D:59-60 `slug`). **Decide by**
   `query access` once it reports pattern bindings (today it does not), or by an allocation count.
7. Whether the S:143, S:150-166, S:327-330, K:39, D:105-107, and D:94-99 workarounds have direct
   forms: an `Option<fn>` field, identity removal from `List<Registration>`, a string slice,
   iteration over `bytes`, `List<u8>.to_bytes()` or `bytes.from_list(out)`, and an infallible
   bytes-to-string conversion. **Decide by** `laser check` on a scratch copy with each direct form.
   An accepted form reclassifies that symptom as *avoidable*; a rejection with a code confirms it.
8. Whether S:245 `let http = client.http` is required (closures may not capture field paths) or
   incidental. **Decide by** `laser check` with `client.http.get` inside the closure.
9. Whether S:312-313 (`for i in 1..lines.len() - 1` with `lines[i]`) counts as index plumbing, given
   that a list slice view would do. It is recorded as a candidate, not counted. **Decide by**
   checking whether a portable `List` slice exists.
10. The incumbent allocation counts that §7.0 bases the budget on. None was measured, so every
    "req at incumbent parity" judgement (S:299, D:83/84) and every allowance is [inferred].
    **Decide by** measuring `client.ts`, `key.rs`, and `app.ts` on the same fixtures.
11. [observed] The value-default subscription variant (0001.018:1008) and the Rust-shaped parser
    slice (0001.018:1011) do not exist yet. The §1.2 stop condition is about the parser slice
    (0001.018:126-133), so this classification cannot evaluate it.
