# Gateway DEFLATE S0 — Draft, 2026-11-10 UTC

[inferred] **Go for the bounded gateway prototype gate; no proof funding yet.**
The product path qualifies and removes S0's Adler blocker. A model-restricted loop within 1.10×
of the named streaming arm looks plausible, but has not been written or timed.

[observed] **Boundary:** fetched exact2 main **`0b5ce1a6909ea7453915f05d98b82fdc9c982a65`**,
`apps/excord/live.ts:405–435 → discord/gateway.ts:146–189 → fflate 0.8.3 Unzlib`.
One context per connection, sync-flush packet suffix, 64-byte/1-KiB push scheduling on native Hermes;
browser JS too. Existing native seam is JSON `native.call`/`later`, not a binary inflater binding.
[BOUNDARY-GATEWAY.md](BOUNDARY-GATEWAY.md) inventories platforms, sizes, limits and other decoder surfaces.

[inferred] **Contract:** one RFC 1950 header per connection, complete nonfinal RFC 1951 blocks through
an empty stored sync-flush block, byte-aligned entry/exit, carried 32 KiB history. No Adler on this path.
Propose bounded `decode one message + history`, strict header/tree/distance/extent/bounds checks,
16 MiB input/output caps and poisoned state on refusal: a restricted tier-(iii) slice, not tier-(ii)
complete-zlib decoding. [CONTRACT-GATEWAY.md](CONTRACT-GATEWAY.md). Limits are proposed; the app does not
currently cap gathered/inflated totals. Its 16 MiB transport hint caps individual socket messages.

[observed] **Corpus:** 102 messages / six connections, 51 messages each parity/heldout, frozen
**06:43:35.662 UTC before timing**. Own fixture worlds, shaped 1/3 MiB READY, ordinary dispatches,
HELLO/ACK, explicit repeated-text gateway-test witnesses. Node createDeflate defaults + Z_SYNC_FLUSH;
90/102 messages require carried history. Shared generators, different recipes/seeds; no live traffic.
Bytes in `_src/a0b/`; [manifest/hashes](gateway-bench/recorded/corpus.jsonl), [freeze](gateway-bench/recorded/freeze.json).

[observed] **Unofficial Studio A M5 Ultra timings:** inflated decimal **MB/s**, parentheses time/zlib-ng.
zlib-ng **2.2.5 `42543906…`**, clang 21 `-O3 -g -mcpu=native`, streaming whole packets,
`inflateValidate(0)` (no checksum accumulation). System zlib **1.2.12** uses the same schedule/flag.
fflate **0.8.3** uses app-like pushes on product-pinned **lean Hermes `d412d3bd…`**, and Node **24.21.0**.

| [observed] Set / cell | zlib-ng | system zlib | fflate Hermes | fflate Node |
|---|---:|---:|---:|---:|
| parity / control | 194 | 153 (1.27×) | 1.2 (165.41×) | 4.7 (41.19×) |
| parity / dispatch | 1,346 | 1,263 (1.07×) | 9.6 (139.53×) | 17.3 (77.86×) |
| parity / READY base | 2,372 | 3,190 (0.74×) | 21.4 (110.65×) | 38.6 (61.51×) |
| parity / READY 1 MiB | 3,111 | 4,633 (0.67×) | 44.9 (69.32×) | 261.0 (11.92×) |
| parity / READY 3 MiB | 3,003 | 4,443 (0.68×) | 41.2 (72.92×) | 272.6 (11.01×) |
| parity / dictionary test | 9,732 | 7,613 (1.28×) | 76.0 (128.00×) | 608.6 (15.99×) |
| heldout / control | 190 | 151 (1.26×) | 2.8 (68.22×) | 3.9 (49.09×) |
| heldout / dispatch | 1,414 | 1,312 (1.08×) | 10.4 (136.28×) | 18.8 (75.03×) |
| heldout / READY base | 1,591 | 2,225 (0.71×) | 15.9 (99.82×) | 25.2 (63.16×) |
| heldout / READY 1 MiB | 3,676 | 5,451 (0.67×) | 46.6 (78.88×) | 230.1 (15.98×) |
| heldout / READY 3 MiB | 3,698 | 5,474 (0.68×) | 45.1 (82.07×) | 325.7 (11.35×) |
| heldout / dictionary test | 10,087 | 8,091 (1.25×) | 74.0 (136.38×) | 572.2 (17.63×) |

[observed] Libdeflate **1.25 `c8c56a20…`** only qualifies for 12 independent controls: parity/heldout
**485/460 MB/s**, **0.40/0.41×** zlib-ng, after appending a final empty block; no streaming claim.
Default zlib-ng checksum accumulation costs **3–26%** here although no trailer is checked.
Whole-packet fflate, both runtimes, is in the [eight-arm table](gateway-bench/recorded/timing-table.md).
System zlib wins READY by ~1.5×, so zlib-ng is the requested denominator, **not the measured ceiling**.

[observed] Two parity sessions, heldout once, seven interleaved rounds: **7,623 samples**, **912,347**
timed message calls checked byte-for-byte against frozen originals; zero mismatches. `uptime` each
invocation, load **2.88–5.97**. Median round max/min **1.147×**, worst **37.61×**; median parity-session
ratio **1.021×**, worst **3.472×**. Small controls include timer overhead. Cell sums use per-message
medians; no product/FFI/UTF-8/JSON/scheduler time. [Method/builds/receipts](gateway-bench/README.md).

[observed] **ISA:** actual Lean decoder, unchanged S0 model hashes: **79/4,238** static sites unsupported.
Hot NEON loop/helper: wider LD1R, Q pairs and unscaled Q spills; table/outer loop: DUP.8H, MOVI.2D,
negative-offset halfword loads; outer/window code also has BLR dispatch (including unused checksum paths).
No Adler arithmetic is needed. Sample confirms inflate_fast_neon is hot. [ISA-GATEWAY.md](ISA-GATEWAY.md).
[inferred] Scalar pattern construction, single-Q transfers, adjusted bases and direct calls look feasible;
their every-cell 10% cost is unmeasured. Do not equate a static form count with slowdown headroom.

[inferred] **Bar to register:** candidate ≤**1.10×** the above exact zlib-ng build/API, **in each of all
12 split/cell combinations**; both parity sessions independently, freeze candidate, then heldout once.
Time strict checks, carried-window updates and required helpers; all executed words must decode under
the unchanged pin. No unproved C copy/check escape. Confirm on a quieter machine before declaring a pass.
Also retain the faster system-zlib READY comparison; passing zlib-ng alone cannot support a ceiling claim.

[inferred] **Three largest risks:** (1) native integration needs a bounded binary operation or pays JSON
copy/serialization through today's binding, plus connection lifetime, mobile budgets and browser fallback;
(2) missing copy/broadcast forms and strict parsing may exceed 10%, particularly small/table-bound cells;
(3) fixtures are not production distribution, 16 MB READY/phone/FFI remain unmeasured, and uncapped
assembled/inflated queues require a product acceptance/memory policy. No model-restricted prototype,
malformed-input oracle, end-to-end gain or proof estimate is delivered. Product gateway tests: 24 pass.
Root `npm run check` receipt: [check.txt](gateway-bench/recorded/check.txt).
