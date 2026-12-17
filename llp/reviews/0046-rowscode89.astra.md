# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/rowscode89.txt, SHA-256 6b28ec4811dab49584a1f900d8855eef93c621d98e2736b1d6638c9c795db9e8

## Independent review

**High — The Lean certificate stops short of the proposed addressing guarantee.** `exactRows` constrains scaled instructions reading a requested root. It does not independently reject other root reads, establish completeness of `requested`, or connect `rowAddress` to the decoded access and its path derivation. `Covered` still admits smaller strides. Prove an exact-address theorem combining `validImage`, `exactRows`, walk or indirect justification, and explicit entry premises. Mutate a second use into an unscaled root access while retaining one valid scaled use.

**High — Entry evidence depends on the caller.** `bind_rows` compares byte counts against bounds, but `laser_inner` constructs both from the supplied lengths. This establishes consistency given trustworthy Rust loans. It cannot independently establish allocation extents. The timed local path also skips `bind_frame` when observation is disabled. Demonstrate equivalent row checks in `check_local`, including malformed extents and overlapping edits. Document the trusted allocation, lifetime, exclusivity and generated binding obligations.

**Medium — The portable contract is incomplete.** `gather` validates links alone. A sentinel-only graph with an empty values column can complete portably while machine admission refuses it. Express the length relation in Lang or establish that every admitted caller proves it. Test both paths explicitly.

**Medium — Projection removes important regression cases.** `project` discards mismatched lengths, high uses and high scratch before comparison. The added examples restore limited coverage. Add end-to-end dispatch fixtures for unreachable high uses, high definitions alone, dirty upper scratch, and mixed handler graphs. Assert branch selection, refusal without mutation, and widened outputs after each pass. Run the ignored Lean mutations under pinned CI.

## Benchmark boundaries

- Prepared comparisons select eligible functions and omit independent specialized Rust. Add that comparator on identical inputs and report eligible visits separately. Verify the rebuilt original against shipping source, flags, allocator and result disposal.
- `live_rust` changes both narrow execution and wide fallback. Add a common-fallback comparison and stratify results by eligibility and handler presence.
- Record paired uncertainty, placement effects, peak allocation, retained capacities and linked code size. The packet supplies no measurements establishing parity.

## Opportunities for K

Try constructing low columns directly with a lossless promotion path on the first high use. Explore keeping the convergence accumulator in a general register and eliminating the repeated graph-header load. Preserve checked loans, pass limits, handler validation and exact addressing. Give optimized Rust the same layout and scheduling opportunities.
