# V2 retune record: unproved recipes on canonical V2 (Studio A, 2026-10-27)

**Status:** Recorded measurement of **unproved** images; no receipts
**Author:** orchestrating agent (Claude Opus 5.5)
**Date:** 2026-10-27 UTC

[observed] This records the official timing of
[V2RETUNE.md](../../arm-d/experiments/V2RETUNE.md). The eleven
`v2retune/bin/*` binaries are the lane's `raw/v2retune/bins/` products.
They were copied to Studio A with scp, and their SHA-256 on Studio A matched
Studio B. `bin/c-O3` and `bin/d-s4v2` are the recorded arm (c) and proved V2
binaries of rec4, rec5 and the parity record. Nothing here is proved.

[observed] Before timing, the orchestrator ran `same-spans.mjs` on Studio B
over `arm-c`, `v2`, `flags`, `immediates` and `loop-cache`. It found 0
differing files and 0 execution failures on 310 held-out files and on
`heldout.cat`, `dev.cat` and `heldout-accepted.cat`. The lane had already
checked the 310 dev files, the dev concatenation and the 32 goldens. On
Studio A, all 13 timed arms were span-equal on both accepted concatenations.
Held-out was used only for checking and the third session.

Machine: Apple M5 Ultra, 256 GiB, macOS 27.0.1, node v24.21.0; lima VM
stopped. Start and end, with load:

    2026-10-27T07:45:33Z
    0:45  up 4 days, 10:04, 1 user, load averages: 1.29 1.70 1.58
    2026-10-27T07:47:24Z
    0:47  up 4 days, 10:06, 1 user, load averages: 1.14 1.53 1.53

SHA-256 on Studio A (`run.mjs` and inputs as in the
[parity record](2026-10-27-studio-a-parity.md)):

    643ef05285ab288b7cddfd1918c29fc62d33a46c6b0214aabd1f381e8b640fb2  v2retune/bin/addresses
    9a9bb17c56a4b900ea3b860fb91e6cd4c5b796d7b8930459ceb5b51193c395a6  v2retune/bin/arm-c
    d40121293f357160463e96c48c303f0857c04cbc608195d1a6e011202a98f7a0  v2retune/bin/flags
    00dff3761be59dd875ce156efbbb76c38d36d0ecd8f6e9e728dc30071f957876  v2retune/bin/immediates
    ae4cacd3c594ba02a341fef3173682659c554f3be5e16fa7e5dbe314843d168d  v2retune/bin/loop-cache
    ecf065d96a0bce29368f3bd2df1bc7e3bf7f5c2f846eaaea73735db330de5ae6  v2retune/bin/newline
    075acaa8cbcf6b43303743be4f3b1b2c1740ba27d4f3c249395c7556ac588b6d  v2retune/bin/parity-loop-cache
    f4b872a78c7bf14fc9b61068fe6610d9506fb09c5519953271804e1766b6ec85  v2retune/bin/routing
    2af278a4b916a0af7c00f4ea7742540a6399360bc28002e787b1ccfd5410bae7  v2retune/bin/state
    99480eaa3fc0a0f2e5564a7f513ab3c4d4d43f42b9a8c38a5252a90db8c37d03  v2retune/bin/v2
    a5802f8312aab280bd8a883931cac883b08b4bf53b94f63d039e6d3c9240fb81  v2retune/bin/v2-reference
    e236a59f2a5bc404a1e6960bb4fce37d5f2a34b99419f53c2efd4dce1344753d  bin/c-O3
    7a310b977e4dfd05518b19a366989f54c3f3d8f67b4e8da18b7b81be185c5753  bin/d-s4v2

Commands, in `~/laser-bench/lexer`, with `$F` the 13 arms in the table's
order and `$R` reversed:

    node run.mjs $F --input inputs/dev-accepted.cat --rounds 9 --iters 50 --warmup 5 --out v2retune/dev-1.jsonl
    node run.mjs $R --input inputs/dev-accepted.cat --rounds 9 --iters 50 --warmup 5 --out v2retune/dev-2.jsonl
    node run.mjs $F --input inputs/heldout-accepted.cat --rounds 9 --iters 50 --warmup 5 --out v2retune/heldout-1.jsonl

[observed] All 351/351 runs exited 0, each consuming the whole input with 0
refusals. Cells give the median of nine round medians in ms, [min–max],
× the session's `arm-c`, and × rebuilt `v2`. Raw rows are in
[2026-10-27-studio-a-v2retune.jsonl](2026-10-27-studio-a-v2retune.jsonl)
(field `session`).

| Arm | dev 1 ms | × c | × V2 | dev 2 ms | × c | × V2 | held-out ms | × c | × V2 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| arm-c (GAP harness) | 2.693 [2.677–2.841] | 1.000 | 0.355 | 2.695 [2.683–2.780] | 1.000 | 0.356 | 1.921 [1.906–1.985] | 1.000 | 0.352 |
| c-O3 (recorded arm (c)) | 2.701 [2.686–2.727] | 1.003 | 0.356 | 2.721 [2.681–2.797] | 1.009 | 0.359 | 1.934 [1.915–2.034] | 1.007 | 0.355 |
| d-s4v2 (proved V2, recorded) | 7.591 [7.579–7.762] | 2.819 | 1.002 | 7.578 [7.566–7.596] | 2.811 | 1.000 | 5.463 [5.449–5.479] | 2.844 | 1.002 |
| v2-reference (sc-s4meas build of V2) | 7.584 [7.562–7.608] | 2.817 | 1.001 | 7.581 [7.573–7.595] | 2.813 | 1.001 | 5.453 [5.447–5.477] | 2.839 | 1.000 |
| v2 (rebuilt from pinned words) | 7.579 [7.565–7.764] | 2.815 | 1.000 | 7.575 [7.562–7.592] | 2.810 | 1.000 | 5.454 [5.447–5.514] | 2.840 | 1.000 |
| routing | 7.156 [7.138–7.173] | 2.658 | 0.944 | 7.150 [7.117–7.290] | 2.652 | 0.944 | 5.147 [5.142–5.158] | 2.680 | 0.944 |
| newline | 6.565 [6.529–6.574] | 2.438 | 0.866 | 6.556 [6.528–6.580] | 2.432 | 0.866 | 4.697 [4.684–4.714] | 2.445 | 0.861 |
| addresses | 6.232 [6.226–6.262] | 2.315 | 0.822 | 6.233 [6.227–6.309] | 2.312 | 0.823 | 4.464 [4.454–4.486] | 2.324 | 0.818 |
| state | 6.057 [6.038–6.255] | 2.250 | 0.799 | 6.062 [6.044–6.075] | 2.249 | 0.800 | 4.333 [4.320–4.360] | 2.256 | 0.794 |
| flags | 5.925 [5.896–5.955] | 2.200 | 0.782 | 5.936 [5.913–5.988] | 2.202 | 0.784 | 4.268 [4.230–4.297] | 2.222 | 0.783 |
| immediates | 5.733 [5.725–5.771] | 2.129 | 0.756 | 5.741 [5.722–5.943] | 2.130 | 0.758 | 4.121 [4.118–4.147] | 2.146 | 0.756 |
| loop-cache | 5.704 [5.698–5.713] | 2.119 | 0.753 | 5.705 [5.700–5.723] | 2.116 | 0.753 | 4.104 [4.096–4.109] | 2.137 | 0.752 |
| PARITY loop-cache (control) | 3.488 [3.464–3.512] | 1.295 | 0.460 | 3.486 [3.468–3.535] | 1.293 | 0.460 | 2.492 [2.484–2.501] | 1.298 | 0.457 |

[observed] Two consistency checks:

- The rebuilt `v2`, the lane's `v2-reference` and the recorded proved
  `d-s4v2` agree within 0.2% in every session.
- The PARITY `loop-cache` control reproduces its parity-record ratio
  (1.293–1.298×).

[inferred] Three readings, all for unproved images:

- **The full useful stack on canonical V2 runs at 2.116–2.137× arm (c).**
  That is 24.7–24.8% less time than V2.
- **The gap to the prototype is the starting point.** Against PARITY's stack
  from `all-postopt` (1.29×), it is about 0.82–0.84 points of arm (c).
  V2RETUNE.md attributes this mostly to private-home and call traffic that
  `all-postopt`'s unproved promotion and inlining had already removed.
- **Price.** A proof campaign for these recipes alone would certify an image
  near 2.1× arm (c), not ~1.3×.
