# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/sweepdraft63.txt, SHA-256 931cd7f6483ec263dd3c0a0ad501c79e62c58c32d61a4e97592ebee2e1393cfc

**Independent review — revise before implementation**

1. **The portable contract has a hole.** `sweep(lo=1, hi=4)` writes below `lo`. Other malformed ranges can mutate scratch before underflow. `try_rows` rejects them, yet .041 promises portable fallback. Make `sweep` private to a validated caller. Define rejection, fuel and trap behavior at the exported boundary. Distinguish four-word span divisibility from graph-row alignment.

2. **One-row equality is insufficient.** Prove an invariant relating remaining count, all four cursors, processed suffix, untouched prefix, carry and accumulated differences. Include zero length, address arithmetic, alignment, alias permissions, read-before-write dependencies, flags, termination and preserved registers. Arbitrary scratch must mean universally quantified scratch. Decode linked instructions independently. A shared parser or mistaken extraction of portable semantics can make both comparisons agree incorrectly.

3. **Simplify the language change.** Accept one optional complete assembler leaf with a fixed typed interface and restricted decoded control flow. Let authors choose registers, scheduling, addressing and branch placement. Check the resulting graph against the portable loop. Specify four 128-bit vector members precisely. Demonstrate the actual caller’s argument and return bindings, including whether an indirect result or packing survives. Two matching listings establish neither.

4. **Challenge the workload.** Measure run-length distributions, transitions through joins and exceptions, discovery, validation, call overhead and full convergence on both graphs. Compare unsplit and split K against equally optimized safe Rust, Rust calling the identical leaf, and shipping Rust separately. Match graph provenance, scratch checks, failure behavior and pass limits. Report paired uncertainty, memory and linked caller work.

**A plausible win:** After the first completed pass, stop a straight run when newly computed `incoming` equals its previous value. Account for that row’s `after` difference first. The remaining lower rows then receive unchanged inputs. Recover outgoing carry from the lowest skipped row. Prove this invariant across exceptional boundaries, offer Rust the same optimization, and measure whether saved traffic outweighs additional loads and branches.
