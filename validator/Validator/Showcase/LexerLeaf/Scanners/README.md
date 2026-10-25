# Scanner helper proofs

[observed] `All.lean` builds every module in this directory and prints the axiom
sets of the completed summaries. The namespace is
`Validator.Showcase.FragmentV1.Lexer.Scanners`.

| Frozen contract | Theorem | Status |
| --- | --- | --- |
| `ident_end_contract a` | `ident_end a` (`IdentEnd.lean`) | Proved |
| `vendor_end_contract a` | `vendor_end a` (`VendorEnd.lean`) | Proved |
| `template_end_contract a` | `template_end a` (`TemplateEnd.lean`) | Proved |
| `number_overflows_contract a` | — | Open |

[observed] The first three theorem statements use the unchanged contracts from
`../Contracts.lean`. Each prints exactly `propext`, `Classical.choice`, and
`Quot.sound`. No completed theorem opens a callee body: `at`, `frame`, and
`threshold_digit` use C1's `Simple` summaries through `Hoare.call_summary_rule`;
`vendor_end` consumes the proved `ident_end` summary through the same rule.

[inferred] Start a continuation of the numeric proof at `ThresholdReadExec.lean`, `ThresholdInvoke.lean`,
`NumberBounds.lean`, `NumberGuards.lean`, and `NumberSyntax.lean`. Those provide
checked threshold calls, decimal marker/exponent positions, mathematical counter
bounds, and signed `.safe` arithmetic certificates. The mantissa, exponent, and
padding loops, their annotation/rank checks, and the universal numeric summary
still require proofs. None of these supporting files asserts that summary.

[observed] Build from `validator/`:

```sh
lake build Validator.Showcase.LexerLeaf.Scanners.All
```

[inferred] The implementation follows C1's small checked execution certificates.
`IdentAllocate` certifies allocator fold prefixes; `VendorBefore0/7/8` split the
prefix paths. Template proofs track a separate map of initialized frame depths,
a cumulative token-tail footprint, an immutable source snapshot, and actual
caller/continuation stacks. `TemplatePath*` are finite branch certificates;
`TemplateLoop` composes them by rank. `REPORT.md` records the lane's exact limits,
verification, milestones, and remaining work.
