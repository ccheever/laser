# Design boundary probes on Laser 3214567e

Stage types.lsrk from the parent directory alongside each probe in
scratch. Use `laser build NAME.lsrk --release --lean --static-lib libNAME.a`.
These probes stay outside sources.txt. The first six show what
goes wrong when a caller uses a handle without its backing store. Each
example deliberately requests a payload from a number. The required fix
is a loan from the producer. Keep the checked, generation-local handles.

| Probe | Rust lines awaiting completion credit | Required loan |
|---|---:|---|
| scan | 1,303 | Expanded expressions and typed shapes from entry and params |
| theme | 1,227 | Job's writable theme scope with declaration lifetime |
| packages | 492 | Parsed package designs and sources in band order |
| bind | 459 | Checked generation and its Plan builder through retry |
| scheme | 91 | Checked token and CSS rows after the last Forma phase |
| retained | 67 | Captured font files through the last grouped read |

The visitor takes ClRead as an operation parameter and still fails.
Storage now builds with a local array of imported ClThemeEntry.
The previous LSR1003 was lifted in Update 7. The live store uses
arenas because the checked tuple lists have input-dependent sizes.

    scan.lsrk: K line 5: [LSR0107] unsupported call target in K
    theme.lsrk: K line 6: [LSR0107] unsupported call target in K
    packages.lsrk: K line 5: [LSR0107] unsupported call target in K
    bind.lsrk: K line 5: [LSR0106] no field `b` on `u32`
    [LSR0106] no field `tokens` on `u32`
    [LSR0107] unsupported call target in K
    retained.lsrk: K line 5: [LSR0106] no field `files` on `u32`
    visitor.lsrk: K line 3: use a scalar, Slice[T] or edit name: Slice[T] in fn inputs
    storage.lsrk: built 2 modules
