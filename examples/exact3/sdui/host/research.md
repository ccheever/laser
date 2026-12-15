# SDUI host experiment

## Role lookup

The reference is the unmodified Exact3 crate. The recorder runs the two
host fixture builders and mounts their frames, then checks every NodeKind
decoded by the wire crate. K groups the contiguous tags, with an explicit
exception for Each, PreviewCard and the two first-party kinds. The role is
a scalar with no heap or retained state. This checks lookup independently
of the core transaction. It cannot establish slot or rollback correctness.

The native linker on the first attempt rejected an SDK target named
arm64e.x1-macos. The local link path in check.sh uses the SDK's linker.
A deliberately incorrect Text role must fail by name on the replay.
