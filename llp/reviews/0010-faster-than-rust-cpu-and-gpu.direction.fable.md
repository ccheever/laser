# LLP 0010 direction panel, 2026-11-09 — Claude seat

**Reviewer family:** Claude
**Provider / runtime:** Claude Code 2.1.321; claude -p --model claude-fable-5-2 --effort xhigh, with no permission bypass (read tools only). The packet was written by a session of the same model, so this seat shares a family with the packet's author
**Reported model:** claude-fable-5-2, effort xhigh
**Date:** 2026-11-09 (Pacific); started 2026-11-10T05:46:38Z, finished 2026-11-10T05:51:41Z
**Redacted:** no; final response preserved in full
**Method:** cli-runner; mutually blind; one pass on the frozen packet; Studio A; repository at fc016771110e239029adb1851521ba1087bb3282
**Input SHA-256:** `d50a38ce8658f1ed94c92885dcecde9cd51b564cb93d78c2cf5113419ba5e983`
**Response SHA-256:** `65f04498553f8a462e137b7a54673ba2cf0fdba3977bb423102ec47ea8fafdb8`

[observed] Independent answer to the [frozen packet](0010-faster-than-rust-cpu-and-gpu.direction.panel-input.md). The seat did not see the other responses or the orchestrator's own answer. The response below is unabridged and advisory; it ratifies nothing. File links in it are absolute paths on the machine where it ran.

---

## 1. Fund first: A, with a checking bar

**Result in four weeks:** exact2 decodes PNG data through a proved DEFLATE decoder.

- **Theorem:** the Arm64 words refine a short declarative RFC 1951 specification, strict on malformed input, standard axioms only.
- **Speed:** within 1.10× of libdeflate on held-out data and exact2's own files.
- **Check:** a fresh kernel replay under 10 minutes and 32 GB, so a stranger can rerun it.
- **Shipped** behind a C ABI, with lane-hours published.

**Why outsiders care:** decoders of untrusted bytes are where memory-safety bugs concentrate and where incumbents drop to unsafe code for speed. The repository shows the gap: plain Rust at 4.7–5.4× `LZ4_decompress_safe`, and `std::str::from_utf8` at 3.9–5.3× simdutf. A third, harder kernel turns two anecdotes into a cost curve: 97 minutes, 5.5 hours, then N. I know of no functionally verified DEFLATE at that speed (unchecked here).

It serves (a) and (b), and (c) only as checking cost, which is what building verified code costs. It does nothing for (d) or for the language: the words sit beside Laser.

## 2. The rest, in order

- **B, boxed at two weeks, in parallel.** Real weights, token agreement, sixteen layers, quiet-machine timings. It is the only (d) evidence, and it rests on one synthetic layer with unexplained fast epochs. If the lead does not survive, bind MLX and stop, as its own bar says.
- **C, narrowed.** Port the three demonstrated levers (priced at 7–11 lane-hours) and write the DEFLATE proof in that shape. Accept the cached replay as the per-merge record, backed by a periodic fresh replay.
- **D, phase 0 only.** Finish today's profiles, which choose the next kernel. Defer phase 1: it is the "reasonably good across the board" work.
- **E.** Let D1 finish, then stop at gate A. Its own text expects its first GPU arm to lose, and its integer class excludes floats, so it cannot reach inference.
- **F: do not start.** The proved lexer image already beats clang's output (0.81–0.84×). The scarce thing is cheap proof and checking per image, not images.
- **Stop:** further lexer images, and the 60 s target for them. Twelve exist, at about 200 lane-hours.

## 3. The assumption most likely to be wrong

That hand-written words inside the pinned instruction model reach libdeflate. UTF-8 and LZ4 are short loops. JSON stopped at exactly this step (1.42× on stage 1, 1.52× on stage 2), and the best proved lexer is 1.55× hand-written NEON. DEFLATE's Huffman loop is branchy and table-driven, nearer the failures.

**Experiment:** the project's own prototype-before-proof step: unproved words for the fast loop and table build, measured against libdeflate, boxed at about 15 lane-hours.

**Stop rule:** slower than 1.10× on any corpus cell after the box means no proof. Take the next kernel from the profile; if none qualifies, B becomes first.

## 4. Is the question right?

No artifact here has all four. Speed with proof lives in machine words beside the language. GPU speed lives in a tile compiler whose floats are trusted. Fast builds exist only for unverified code that runs 1.7–3.8× slower than Rust. Asking for all four at once favors proposals like E, where one proof is given four jobs and two are unmeasured.

I would ask instead: **where must the incumbent choose between safe and fast, and can Laser refuse that choice?** Then (c) becomes "how cheaply can a stranger check the proof", and (d) is a separate bet judged on its own bar.

A consequence to accept knowingly: these are proved-kernel results, not language results. `laser prove` closes 0 of 134 obligations unconditionally.

## 5. Confidence

62.
