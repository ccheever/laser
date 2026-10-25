# Scanner helper proofs

[observed] `All.lean` builds every module in this directory and prints the axiom
sets of the completed summaries. The namespace is
`Validator.Showcase.FragmentV1.Lexer.Scanners`.

| Frozen contract | Theorem | Status |
| --- | --- | --- |
| `ident_end_contract a` | `ident_end a` (`IdentEnd.lean`) | Proved |
| `vendor_end_contract a` | `vendor_end a` (`VendorEnd.lean`) | Proved |
| `template_end_contract a` | `template_end a` (`TemplateEnd.lean`) | Proved |
| `number_overflows_contract a` | `number_overflows a` (`NumberOverflows.lean`) | Proved |

[observed] All four theorem statements use the unchanged contracts from
`../Contracts.lean`. Each prints exactly `propext`, `Classical.choice`, and
`Quot.sound`. No completed theorem opens a callee body: `at`, `frame`, and
`threshold_digit` use C1's `Simple` summaries through `Hoare.call_summary_rule`;
`vendor_end` consumes the proved `ident_end` summary through the same rule.

[observed] `NumberMantissaLoop`, `NumberExponentLoop`, and `NumberPaddingLoop`
prove `MantissaInv`, `ExponentInv`, and `PaddingInv` through actual checked
execution. `NumberPost` proves the final counter bounds, including unassigned
exponent/order on the early-zero path. `NumberOverflows` composes initialization,
all three loops, signed exponent/order calculation, and every return branch.
`ThresholdReadExec` and `ThresholdInvoke` consume the frozen threshold summary;
`NumberBounds`, `NumberGuards`, and `NumberSyntax` discharge arithmetic and
grammar-derived guard obligations. No execution-success premise is added.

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
