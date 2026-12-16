# Window and viewport

The share cursor starts at zero. Each step yields an emission or the
next cursor over title, text, URL and picture IDs. Cursor zero after a
step means stop. The output packs kind in the high word and the scalar
or unmodified node ID in the low word. An explicitly empty URL emits
only (15, 0). Node zero remains distinct from a missing origin.

The remaining entry points check borrowed UTF-8, controller reports,
launch inputs, viewport status and column output capacity. The Apple
root supplies the byte-identical base snapshot for Unicode scalars.

## Controller

Both controller exports call the generated binding for
`controller/entry.lsrk`. It decodes the presence bits into
`AppleControllerRequest` and calls `apple_shared_session_controller` in
`../shared/sessions.lsrk`. Bit 0 distinguishes the regions entry, bit 1
is Canvas, and bits 2 through 4 indicate sample, keyboard and regions.
The adapter converts float bits and executes the resulting host operation.
The 33 input words are node, generation, side insets, keyboard, sample
dimensions, four safe-area edges, cover, regions presence and 20 edges.
Word 33 in the output distinguishes a supplied zero keyboard from absence.
Code 1 requests the engine call, −1 refuses it, and −2 rejects malformed
internal buffers or unknown flags. The host returns the engine's recorded
status unchanged. The engine and resize method belong to other rows.

Run `./check.sh` here. The extra harness compiles the original macro and
the installed replacement against the same recording engine and compares
128 traces, including both entry points, boot failure and both profiles.
Skipping the K call and replacing its answer must each change both entry
points in both profiles. The ordinary Apple check also installs this macro
in the disposable session crate. Use `python3 -B oracle/controller.py mutate`
only after editing the entry. The older wire suite retains its own sample.
