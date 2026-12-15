# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/loopcode277.txt, SHA-256 145c0045c7b29436644adef8080fdc981a0c9057f8b4cc289173d06d9a02557e

**Patch Review**
- **Ownership/edit regression:** `check_call_signature` does not reject `ParamMode::InOut` when `a.mode` is `None`, and `elaborate_calls` fills missing modes from `sig_params`. Calling a template without `edit` or a label compiles silently, violating 0043.025.007's both-calls rule. Operation calls also rely on `target.requires_named_args`, allowing positional calls to named `<4`-arg signatures.
- **Identity & proof ordering:** `order_functions` sorts instances by template `span.start`. When a template precedes its target (as `apply` precedes `inc` in 0043.025.006), the instance sorts before its callee, breaking the Lean callee-before-caller invariant.
- **Collisions & malformed K:** Duplicate templates overwrite `templates` silently. If a template shares a name with an ordinary `fn`, `finish_instances` misses `fn_by_name.contains_key(name)` and Pass 3 elaborates the template as an ordinary function with the wrong `FnId`. User `__kfn_*` names silently collide with `instance_name` and trigger `reject_cycles`. Unit templates (`ret_ty: None`) get `Ty::Hole` instead of `Unit`. `order_functions` indexes `positions[f.id.0]`, risking an OOB panic whenever `fn_sigs` and `functions` diverge.

**Rust Comparisons & K Speedups**
Comparing `choose_bound` against generic Rust conflates ABI boundaries and runtime dispatch with predicate cost; LLVM also inlines predicates and leverages `&mut` `noalias`. K can narrow the gap without weakening guarantees by: (1) inlining small verified `no_gc` targets post-verification (enabling constant folding on `every`); (2) emitting `noalias` from exclusive `edit` loans to hoist invariant loads; (3) eliding bounds checks (`dst[n]`, `world[j]`, `stamps[j]`) proved by existing loop and length guards.
