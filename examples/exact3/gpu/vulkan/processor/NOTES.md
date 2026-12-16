# Processor integration

Keep the existing numeric stage, vector file and primary evidence keys
for the lead's linked, targeted and Wasm runners. Additional typed
replays use a separate stage. No host requests or additional providers.

## For the lead

No schema change requested. The processor tests live in the admission
test executable. They are private test modules with no public library
link from gpu-census. The root owns the Linux dependent overlay.

The root `./check.sh build` at 31a620780c stops before compilation with

    workers/join.txt omits ['workers/compiler.lsrk', 'workers/compiler_owner.lsrk', 'workers/handoff.lsrk', 'workers/warm_queue.lsrk']

These are separate owner units according to workers/NOTES.md. Please
exempt those four nonportable files from the completeness check in
oracle/combined.py. A scratch checkout containing exactly the listed
sources built all 47 production units on both targets (2803/4206).
