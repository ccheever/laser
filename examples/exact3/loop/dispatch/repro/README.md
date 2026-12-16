# Dispatch boundaries

Run `python3 -B repro/check.py` from dispatch with the lane environment
and a private TMPDIR. It checks which sibling directories actually exist
before staging the missing imports in temporary storage. Each call uses
the PLAN entry signature. A new sibling invalidates the corresponding
missing-module result and needs an integration run.

The catalog case stages the actual shared unit_catalog and types modules.
The Wasm driver supplies a five-word header and 28 words for every unit,
with empty valid spans and absent readings. It checks the ABI status
and the K return separately. These are structural rows to isolate the
catalog limit. They do not model an entire TOML project.
