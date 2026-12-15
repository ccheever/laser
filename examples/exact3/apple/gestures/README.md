# Gesture bridge

K reduces ordered lifecycle events, negotiates scroll flags and style
updates, validates the nine viewport fields and decides pointer refusal,
touch ownership and reorder results. A rejected down returns zero even if
the runtime reports a claim. A later lifecycle event can lower the state.

Run ./check.sh motion to compare the stock feature build with the
Apple bridge and the published exact-motion K implementation linked
together. It uses 63 additional lines of feature test scaffolding and
the provider's own adapter generator. The local vendor directory
contains all 76 inputs to the provider join unchanged.

The local oracle has 74 lines and the disposable adapter has 29 lines.
Shared scaffolding is counted in the crate README. Run ./check.sh for the
comparison and ./check.sh mutate for the mutation sample.
