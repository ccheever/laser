# Processor integration

Keep the existing numeric stage, vector file and primary evidence keys
for the lead's linked, targeted and Wasm runners. Additional typed
replays use a separate stage. No host requests or additional providers.

## For the lead

No schema change requested. The processor tests live in the admission
test executable. They are private test modules with no public library
link from gpu-census. The root owns the Linux dependent overlay.
