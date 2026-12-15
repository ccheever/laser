# Independent audit response for music

The review found a Linux link failure, three accepted changes to behavior
and an unverified copy of the math port. The fixes below run in
`bash check.sh`. The clean archive on Darwin arm64 also passed
`env -u RUST_TREE bash check.sh k-only`. The file hashes in the archive
were identical before and after both commands. Linux was unavailable for
a direct rerun.

| Finding | Change and evidence |
|---|---|
| F2 | The freestanding LLVM build could emit an unresolved `memmove`. The Wasm clang launcher enables bulk memory, which supports overlapping ranges through `memory.copy`. The linker receives an 8 MiB stack. Node instantiates the release module without imports and runs all 15 exported checks. |
| F3, M4 | Seeking to exactly the number of frames selects the last frame for a nonempty track. The boundary test checks position, retirement of the old generation and subsequent queue state. Changing the inclusive comparison fails `test_music_seek_exact_end`. |
| F4, M5 | Rendering exactly 1024 frames consumes the last slot and restores credit at the boundary. The strict comparison mutant fails `test_music_credit_at_block_end`. |
| F5, M8 | With tied minimum gains the first minimum must be evicted. A fifth play makes the identity audible. The last-minimum mutant fails `test_music_evict_first_minimum`. |
| F6 | Removed the renamed sine implementation. Both crates now join identical game/math types and turn sources with the original license. The driver links Cargo's libm 0.2.16 artifact and checks each binary32 result, accepting NaNs by class. Both functions matched on all 1,000,014 inputs. On this host the platform library differed 59 times for sine and 105 times for cosine, each by at most one ULP. |

The additional five compiled mutants in `oracle/audit_mutations.tsv`
include M3 and M6 for the predictor and gain clamps. The original
twelve controls still run. Six supplemental Rust tests run against
both the original implementation and the adapter, including the three
review boundaries. The integrated suites passed 4 music, 26 audio player
and 6 supplemental tests. The independent K count is 37 after excluding
two repeated owned-buffer cases.

## Further checks

* R9. A scratch copy of every generated Rust binding has an early return
  controlled by `PORT_SKIP_K`. The check requires the clock test to fail
  and its output to identify the skipped K entry. A build failure alone
  cannot pass the control.
* R10. The adapter has no serialization derives. K owns parsing,
  decoding, scheduling and ring updates. Rust lends buffers, invokes
  callbacks and constructs public result and error values.
* R11 and R12. The seeded generator compares a million headers and a
  million blocks, including exact error payloads and destination contents.
  Rust and K agreed on 770,510 header refusals and 488,178 block refusals.
  The generator prints a differing input before stopping. Integration
  counts come from Cargo logs. The evidence includes the compiler pin
  and the Rust compiler version used in the run.

Four implementation files and one replayed test file qualify at rung 3.
The portable ABI addresses slices with u32 lengths. This check makes no
claim about a wider address space.
