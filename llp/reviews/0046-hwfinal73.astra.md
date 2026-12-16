# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/hwfinal73.txt, SHA-256 d324f2b2a4ce667bea633a07cd34095bfe7cbaafe8d947db840e595435c4b74f

**Verdict — No blocking displacement defect found in the supplied revision.** The signed pair encoding, unsigned scaled single encoding, and native bounds checks agree for valid incoming cursors.

- Pair displacements correctly use signed seven-bit units of 4, 8 or 16 bytes. Singles correctly use unsigned twelve-bit units. Misaligned and out-of-range displacements are rejected.
- The native guard checks backward reach separately from forward extent, including both pair elements and any writeback. The maximum single-access extent is 32,768 bytes, representable by the emitted `mov` and independently expected word.
- Fixed offsets preserve the base. The interpreter’s additional `next` check is redundant for valid incoming cursors but does not reject valid fixed accesses.

**Residual assumption.** The interpreter excerpt does not explicitly require `old <= extent`. With extent 16, cursor 24 and `ldp x3,x4,[x2,#-24]`, its displayed checks pass while native execution rejects the cursor. This becomes a correctness defect if earlier interpreter operations can establish such a cursor. The packet does not establish reachability. I would explicitly check the incoming cursor to eliminate that dependency.

**Coverage gap.** The supplied probes exercise negative writeback and positive fixed offsets, but no negative fixed pair. Add an exact-end cursor with `#-16`, repeat the access to verify base preservation, and test backward underflow. Exercise maximum scaled singles at exact extent and one byte short, checking loaded values as well as status.

**Rust comparison and faster K route.** The hardware summaries establish no speed advantage. Fewer graph steps can still incur greater native instruction and memory costs. Experiment with paired Q loads at fixed displacements from one cursor, followed by one checked cursor advance per block. Preserve ownership, exact tail handling, fuel accounting and all trial checks. Compare against equally vectorized optimized Rust and shipping Rust using paired timings, uncertainty and memory costs before claiming parity or adoption.

Packet-only review. No execution or independent verification of the omitted preflight path.
