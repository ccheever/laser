# App calls

K checks carrier inputs and the 64-turn limit, classifies local packages,
matches full store source names including CRLF, decides when a worker is
idle, advances live stream sequences and classifies nested completions.
Each stream commits only after engine acceptance. Zero denotes refusal.

The local oracle has 76 lines and the disposable adapter has 36 lines.
Shared scaffolding is counted in the crate README. Run ./check.sh for the
comparison and ./check.sh mutate for the mutation sample.

From the Apple root, python3 -B oracle/features.py calls runs the
ibex-carrier and app-modules profile. All five unmodified carrier tests
passed with stock Rust and with these K adapters. The separate
[feature evidence](feature-evidence.json) lists the cases. The profile
still uses the real Ibex VM for bytecode and the real Swift host.
