# Design boundary probes for Laser 335a4d45

Stage types.lsrk from the parent directory alongside each probe in
scratch. Use `laser build NAME.lsrk --release --lean --static-lib libNAME.a`.
These are negative examples outside sources.txt. The first six show what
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

The two remaining probes isolate compiler restrictions. The visitor
takes ClRead as an operation parameter. Storage needs a local array
of imported ClThemeEntry. The current code works around both with
scalar slots, slices and operations over ordinals. Neither restriction
justifies duplicating the shared declarations.

    scan.lsrk: K line 5: [LSR0107] unsupported call target in K
    theme.lsrk: K line 6: [LSR0107] unsupported call target in K
    packages.lsrk: K line 5: [LSR0107] unsupported call target in K
    bind.lsrk: K line 5: [LSR0106] no field `b` on `u32`
    [LSR0106] no field `tokens` on `u32`
    [LSR0107] unsupported call target in K
    retained.lsrk: K line 5: [LSR0106] no field `files` on `u32`
    visitor.lsrk: K line 3: use a scalar, Slice[T] or edit name: Slice[T] in fn inputs
    storage.lsrk: K line 4: [LSR1003] a local record array needs a locally declared row
