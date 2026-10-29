# Control row

[observed] [Proof.lean](Proof.lean) closes
`STune.Split.Control.proof : STune.Split.ControlRow` by replaying the actual
source trace through the checked target projection. It imports no other tune
row directory. The frozen row and assembly files are unchanged.

[observed] The proof checks all 964 block replays and all 6,027 source instruction
side conditions in the kernel. Calls use their actual destinations; saved link
values retain their source and target code origins.

[observed] [REPORT.md](REPORT.md) records verification, decisions, timings, and
the complete local file inventory. Import `STune.Split.Control.Proof` to use
the closed row; package-wide assembly remains the orchestrator's integration
step.
