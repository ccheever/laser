# C1 lexer helper proofs

[observed] [All.lean](All.lean) imports the twelve complete summaries and prints
their axioms. Each exported theorem has exactly its frozen contract type from
[Contracts.lean](../Contracts.lean), with no added execution or allocation premise.

| Function | Proof module |
| --- | --- |
| space | [Space.lean](Space.lean) |
| letter | [Letter.lean](Letter.lean) |
| digit | [Digit.lean](Digit.lean) |
| word | [Word.lean](Word.lean) |
| hex | [Hex.lean](Hex.lean) |
| punct | [Punct.lean](Punct.lean) |
| at | [At.lean](At.lean) |
| threshold_digit | [ThresholdDigit.lean](ThresholdDigit.lean) |
| trimmed_end | [TrimmedEnd.lean](TrimmedEnd.lean) |
| declaration | [Declaration.lean](Declaration.lean) |
| frame | [Frame.lean](Frame.lean) |
| emit | [Emit.lean](Emit.lean) |

[inferred] Import individual modules to keep dependencies narrow, or import
`Validator.Showcase.LexerLeaf.Simple.All` when assembling the frozen
`HelperSummaries` record alongside C2's four proofs.

[observed] The generic checked-path, loop, symbolic-evaluation, and memory rules
are documented in [FragmentV1Rules](../../FragmentV1Rules/README.md). The
[handoff report](REPORT.md) records verification, decisions, and UTC milestones.

