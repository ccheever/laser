# LLP 0047, Compiler alternatives — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/directions70.txt, SHA-256 c4cf0e854f1859c93adb7e0280f1d55cd74537f4a7baaea4f26c73a65b3d5ff9

## Challenge the framing

LLP 0047 still treats finding a fast implementation as the central problem. The measurements suggest asking **which computation should survive compilation?** The strongest opportunity may be eliminating work that both the portable program and its carefully scheduled counterpart perform faithfully.

The 20–23% improvement measures a hand fixture against K. The 24–25% improvement over shipping Rust includes a representation change. Neither establishes a K advantage. Prepared Rust wins integrated liveness by 4–5%. Moreover, the layout intervention barely moved the optimized Rust competitors. Static panic sites establish no dynamic cost. Require a matched, independently optimized safe Rust implementation of every proposed algorithm, including its caller.

## Seven competing bets

### 1. Compile away the confirmation pass

Derive a sufficient condition for stability from read order. In a reverse sweep, record targets read before their own update, including self and exception edges. If none subsequently changes its incoming value, repeating the sweep produces identical rows.

**Experiment.** Build a conservative 64-bit hashed target set during construction. Count avoidable sweeps on both apps. Preserve logical pass counts, exhaustion and observable effects, including fuel.

**Kill** if tracking costs exceed saved work or reproducing observable boundaries requires the full sweep.

### 2. Allocate storage backwards from consumers

Make the final consumer determine physical representation. Treat intermediate arrays as logical views whose storage the compiler must justify allocating.

**Experiment.** Trace construction through PC-map consumption. Prototype writing one liveness column directly into its final home under an exclusive loan. Measure eliminated copies, initialization and peak storage. Reject overlapping or prematurely visible destinations.

**Kill** if required lifetimes prevent reuse or scattered writes erase the gain.

### 3. Compile the effective bit universe

Infer a smaller computational domain from construction. Starting empty, ordinary transfers and exception masks cannot introduce bits absent from the union of uses.

**Experiment.** Generate one-, two- and four-lane variants selected by that union. Preserve original register numbering and materialize zero lanes where required. Prove closure in Lean. Test the straight-line `run` separately.

**Kill** if real functions rarely narrow or dispatch and expansion consume the savings.

### 4. Synthesize the observable predicate

Let an agent search for cheaper sufficient statistics instead of reproducing intermediate values.

**Experiment.** Enumerate small Boolean reductions for convergence. On pass one, OR of newly computed incoming rows has exactly the required nonzero predicate, eliminating the separate uses reduction. Prove the identity and test later-pass counterexamples where uses obscure changes to `after`.

**Kill** if synthesis needs solver-specific rules or fails to improve generated code over ordinary simplification.

### 5. Prove algorithms one bit at a time

Exploit independence across register bits. Factor the proof into a scalar Boolean transition, a theorem lifting it across lanes, and a separate global stopping argument.

**Experiment.** Check ordinary, self and exception transitions against the bit oracle using Lean and finite truth tables. Mutate mask order, lane selection and read timing. Transfer the lifting theorem to `run`.

**Kill** if the proof expands per register or requires redoing the entire argument for a different vector width.

### 6. Make optimization a checked sequence of edits

Give agents instruction-level control through independently checkable transformations. Retain the original program’s outstanding obligations across equivalent edits.

**Experiment.** Compare symbolic live outputs and control successors around the three-word scheduling change, explicitly modeling flags. Accept the carry-preserving move, reject the flag clobber, and transport the byte-588 obligation. Repeat on a holdout loop.

**Kill** if small edits routinely require whole-function rediscovery or can silently discharge an unresolved premise.

### 7. Compile a portfolio with a measurable ceiling

Perhaps no single representation or algorithm wins across functions.

**Experiment.** Measure an oracle selecting among compact, prepared and scheduled implementations per function, charging construction and conversion. Train a tiny dispatch rule on Mini React using cheaply available structural counts. Test on Dashboard, then reverse.

**Kill** if even oracle selection offers little headroom or learned choices fail to transfer.

## My top two

**1 and 2.** The first attacks repeated computation. The second attacks the boundary where the best Rust comparison currently wins. Both could change the integrated cost substantially without introducing a general backend.

Combine 1 with 5 and 3 with 4. Evaluate 2 independently before adding dispatch. Keep 6 separate from algorithm discovery so proof reuse cannot conceal an incorrect starting implementation.

Retain portable K, inspection-only Arm64 and shipping Rust. Measure paired uncertainty, memory, checking latency and edit cost independently. A shared algorithmic win benefits both languages. Credit K specifically only for an additional demonstrated advantage at equal guarantees.
