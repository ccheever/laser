set -euo pipefail
# The mutator runs this command in an independent source copy.
(cat providers.lsrk; xargs cat <join; cat cases.lsrk) >trial.lsrk
"$LASER" build trial.lsrk --target=wasm32 --lean --release -o trial.wasm >build.log
node wasm.mjs trial.wasm "$(grep -c '^pub fn test_gc_queue_' cases.lsrk)"
