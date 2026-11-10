# LLP 0010 — direction panel input, 2026-11-09 (frozen packet)

**Question:** ccheever, 2026-11-09: "Should we re-ask the question again: What should we do from here that might be compelling if we care about (a) fast executing code (b) verfificable code (c) fast building code (d) leveraging GPUs ?"
**Date:** 2026-11-09 (Pacific); sent 2026-11-10T05:46:38Z
**Seats asked:** GPT (codex exec, gpt-6-astra, max, read-only), Claude (claude -p, claude-fable-5-2, xhigh), xAI (grok, grok-4.7, xhigh). Muse was tried and refused: "model `muse-wonder-full` does not exist or you lack access". The panel sat three.
**Method:** `panel` skill; all seats mutually blind; one pass on this exact text; run on Studio A with read access to the repository at fc016771110e239029adb1851521ba1087bb3282. The packet's facts were assembled by the orchestrating session (Claude Fable 5.2) from two read-only surveys of that revision. The packet names candidate directions without ranking them and does not include the orchestrator's own answer.
**Packet SHA-256:** `d50a38ce8658f1ed94c92885dcecde9cd51b564cb93d78c2cf5113419ba5e983`

[observed] The text every seat received, unabridged:

---

You are one reviewer on a panel. Do not spawn agents, clone anything, run remote
commands, use the network, or edit files. Read only. You are at the root of the
repository; you may read its files to check or extend the facts below.

## The question

ccheever, who directs this project, asked on 2026-11-09:

> "Should we re-ask the question again: What should we do from here that might be
> compelling if we care about (a) fast executing code (b) verfificable code (c) fast
> building code (d) leveraging GPUs ?"

Answer that question for the project as it stands today. You are being asked for
direction, not for a review of any one document.

## Context

Laser is a programming language and toolchain designed and built almost entirely by AI
agents under ccheever's direction. Design documents are "LLPs" under `llp/`. Its stated
goals (LLP 0000.000): agent-native; a very high performance ceiling; fast compilation;
replacing Rust and TypeScript in three products (exact2, an application runtime;
snapback4, a storage/sync system; Exposé, an operating system), which run mostly on
Apple Silicon; and being as cheap as possible to verify formally. Work is done by
agent "lanes" costing lane-hours; a human reviews specifications and decisions.

Things ccheever has said, newest first:
- 2026-10-27: "if being faster than rust is our most important goal here, is there a
  path to that?" He then accepted: the headline is distance to hand-tuned code, with
  the proof tier and the agent-hours; speed against Rust on product paths is the floor
  (LLP 0010 §9).
- 2026-10-27: "i think a lot more work will move to GPUs", and, against a panel's
  advice to defer it, "let's build the tile compiler now", for local model inference
  in Exposé.
- 2026-10-24: "I am more interested in a compelling result than something practical,
  so something bold that can really be verified and might be really fast in certain
  situations feels more interesting than something that is just reasonably good across
  the board."
- 2026-10-23: verification matters "because security holes have become such a big
  problem".

## Where the project stands (facts, with sources in the repository)

**Fast and verified, on CPU.** (`llp/0002.003-validated-native-backend.rfc.md`,
`llp/0002.003.001-…`, `llp/0002.003.003-…`)
- UTF-8 validation: 244 hand-written Arm64 words, proved by Lean against a 25-line
  declarative specification, at 0.992–1.003× simdutf. Proof cost about 97 lane-minutes.
- LZ4 block decoding: 250 hand-written words, proved against a 92-line specification,
  strict on malformed input, at 1.000–1.017× `LZ4_decompress_safe`. About 5.5
  lane-hours.
- The exact2 lexer: twelve proved images. The newest runs at 0.809–0.835× the time of
  the same Laser program compiled through C and `clang -O3`, and about 1.55× a
  hand-written NEON lexer. These proofs refine the program's own frozen IR, not a
  declarative specification. The fast images came from free search plus a proof per
  image; the lexer campaign cost on the order of 200 lane-hours in total.
- JSON parsing stopped before any proof: its serial stage reached only 1.52×
  simdjson's (`llp/0002.003.002-…`).
- UTF-8 and LZ4 have no link to Laser source at all: they are proved machine words
  beside the language. Only the lexer has a proved source-to-IR link, per program.
- Proof *writing* has become cheap: recent proofs came in at 15–30% of their priced
  cost (`llp/0010.001-…`).

**The certified compiler path is far behind free search.** A checker experiment
(`llp/0010.001-checker-experiment.plan.md`) tried a fixed set of certified
optimization passes on the lexer and LZ4. The best images were 8–10× slower than the
hand or free-search words; both stop rules fired; ccheever stopped it on 2026-11-02.

**Checking proofs is slow.** (`llp/0010.002-cheap-checking.plan.md`) A fresh kernel
replay costs 414 s for LZ4 and 10.9 hours and 69.6 GB for the twelve lexer headlines.
The target is a per-image "delta" check within 60 s and 32 GB. It is not met: LZ4 is
projected at 35–45 s once one lever is ported; the lexer cases at 100 s to 400 s or
more. Large levers were demonstrated in scratch packages (114 s to 3.75 s; 230 s to
0.21 s; 65.5 GB to 2.6 GB) and are not yet ported. The program has been waiting since
2026-11-03 on two questions for ccheever.

**The language against Rust, on ordinary code.** (`llp/0008-improvement-loop.rfc.md`,
`llp/0007-…`) Laser programs compile through a C emitter (still at `-O2`). Against
fresh Rust arms: key encoder 1.7× slower; parser 1.7× slower in CPU time after both
arms were tuned; lexer 3.8× in CPU time in the ledger. No product hot path from
exact2, snapback4 or Exposé has been ported or measured: LLP 0010's phase 0 (pick
product paths from profiles, score against the strongest Rust) and phase 1 (pass
proved facts to clang, PGO) have not run. Two lanes started profiling exact2 and
snapback4 on 2026-11-09.

**Build speed.** Checking is about 2 ms warm; lowering under 1 ms; C emission under
10 ms; "the system compiler is the whole build cost" (`llp/0007-…`). One comparison
exists: a small program's cold build, 1.6 s for Laser through C against 3.0 s for
cargo. No incremental or cached build exists (the planned cache, Sunfish, is not
built). For verified artifacts the build cost is the proof checking above.

**GPUs.** (`llp/0010-faster-than-rust-cpu-and-gpu.rfc.md` §5.7.7, `bench/tile/`,
`crates/laser-tile/`) A tile compiler for Metal exists: a small tile IR, schedules
searched on the device, a race and barrier checker run on every emitted kernel, and
Lean proofs of exact 4-bit dequantization and of output-tile disjointness. On one
synthetic transformer layer, unofficial timings: decode 137 µs against MLX 161 and
llama.cpp 199; prefill 1,314 µs against MLX 2,308 and llama.cpp 2,692. Open: a real
model with trained weights and token agreement; sixteen layers with an advancing
cache; official timings; unexplained fast timing epochs. No Laser *source* has run on
a GPU: tile kernels are written in the IR's text form. LLP 0010's phase 2 (bulk
operations as Metal shaders; Exact's SVG filter pipeline against its hand-fused Metal
arm) has not started. Vendor compiler, driver and float results are trusted.

**Source-level proofs of ordinary Laser code are weak.** `laser prove` on the key
encoder: 0 obligations proved, 5 proved under assumptions, 129 unknown
(`llp/0002.001-…`, 2026-10-24).

**Activity.** Nothing was committed between 2026-11-03 and 2026-11-09.

## Directions the orchestrating agent has considered

In no order, and you may reject all of them:

A. **Proved kernels at the hand-tuned ceiling, shipped.** Extend the UTF-8/LZ4 method
   to the kernels a product profile says matter (for example DEFLATE, which exact2's
   live decoders use), and ship one into a product behind a C ABI.
B. **GPU inference end to end.** Finish the tile compiler's bar on a real model.
C. **Cheap checking.** Bring the per-image check under 60 s before anything else.
D. **The language's floor against Rust.** Run LLP 0010's phases 0 and 1 on product
   paths, including build time against cargo.
E. **Proved bulk derivations** (`llp/0006.043-proved-bulk-derivations.rfc.md`): a
   serial reference, a bulk form proved equal through a small certificate, the same
   form scheduled on CPU and GPU with integer results equal by theorem.
F. **Validate clang's output** for fragment kernels instead of generating code
   (LLP 0010 §4.4's possible end state).
G. Something else.

## What to report

At most 600 words, in this order:

1. **The one direction you would fund first**, and the single demonstrable result it
   should produce within about four weeks of agent time. Say why that result would be
   compelling to someone outside the project, and which of (a)–(d) it does and does
   not serve.
2. **Your ranking** of the remaining directions, one line each, including what you
   would stop.
3. **The load-bearing assumption** in your first choice that is most likely to be
   wrong, and the cheapest experiment that would expose it, with a stop rule.
4. **Is the question itself right?** If caring about all four at once is the wrong
   frame for this project, say what frame you would use instead.
5. Your confidence in your first choice, as a number from 0 to 100.

Do not report nitpicks or implementation details.
