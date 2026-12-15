# Integration

Append the files in join after the core prelude. Input wire tags use
the released order in types.lsrk. Keep the two-contact option explicit.

## For the lead

No changes requested to types.lsrk.

The integrated join now uses the GDReader, codec and shape definitions
provided once by base/data.join before events. Local
standalone builds use event vendor copies. Only append commands.lsrk
for development. Select GC_DEVELOPMENT_DELIVERY=false in that build.
No other configuration requires editing the input wire format.

The aggregate at 57ddbe47c stopped in tree/batch.lsrk:114 on the
GcPoseCount mismatch recorded in LEAD-NOTES.md. The isolated production
build uses both shared manifests and the events join. The development
ABI test library is separate from the production manifest. InputFault
uses a one-based u32 in GcInput.fault with zero for normal execution.

For queue and history, gc_events_insertion returns the insertion
index in the low word and the argument rank in the high word.
gc_input_admit needs detached candidate storage and the count of
decoded arguments. Only a zero status commits length and arguments.
The frame layout and the remaining mutable Rust Vec loans
are described in README.md.
