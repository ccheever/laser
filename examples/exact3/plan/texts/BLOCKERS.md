# Plan texts limits

## Friction

The first native build of hour.lsrk failed with `ar: illegal option -- D`
and `ar rcsD failed (exit status: 1)`. Use the installed llvm-ar from
a scratch PATH. The first standalone Rust link failed with
`could not parse bitcode object file` (Rust LLVM 23 and Apple LLVM 21).
The Rust driver now uses rustc's own fat LTO.
