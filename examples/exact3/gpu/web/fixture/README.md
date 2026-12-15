# Web GPU acceptance fixture

The K interface produces an EGPU recording or a refusal. A caller lends
storage, publishes exactly the returned prefix and drops it after decoding.
K assigns offsets, handles, commands and lengths. A trap discards the job.
Coverage lists what has been implemented.

| Rust | K | Owner |
|---|---|---|
| scene(g) | wf_scene | K selects surface 0, side 256 and slot 0 |
| scene_at(g, surface, size, slot) | wf_scene_at | K builds the frame arena, layouts and draw sequence |
| case(g, kind, k) | wf_case | K selects the variant, upload size and refusal |
| replies main | wf_file | K produces schema then hex corpus, host writes the two files |

Run `./check.sh` in this directory. The benchmark compares construction
and encoding of scene(1) in alternating order, checking every output.

Both fixture tests run with GPU_WEB_RECORD set. The adapter decodes the
K recording into the dependent's device types. A zero count maps to the
original unknown-case panic. A short output loan reports the exact u64
requirement for retry. The generator requests two writes in order. The
host stops on a failed write. Run `./check.sh bench` for raw pairs.

Scaffolding comprises 74 lines of Rust vectors, 30 of measurement, 41 of
adapter including linking and file writes, 155 of Python and 11 of Node.
The order file joins unchanged device and base sources before local K.
