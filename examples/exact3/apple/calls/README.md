# App calls

K checks carrier inputs and the 64-turn limit, classifies local packages,
matches full store source names including CRLF, decides when a worker is
idle, advances live stream sequences and classifies nested completions.
Each stream commits only after engine acceptance. Zero denotes refusal.

The local oracle has 76 lines and the disposable adapter has 36 lines.
Shared scaffolding is counted in the crate README. Run ./check.sh for the
comparison and ./check.sh mutate for the mutation sample.
