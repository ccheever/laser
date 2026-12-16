## For the lead

The merged parent build fails before the readings group with

    workers/join.txt omits ['workers/owner/compiler.lsrk', 'workers/owner/compiler_owner.lsrk', 'workers/owner/handoff.lsrk', 'workers/owner/warm_queue.lsrk']

In oracle/combined.py, group_files should prefix WORKER_OWNER paths
with workers/owner/ and take the access owner paths from access/join.txt.
The former access/owner/order.txt is absent. The windows writer imports
surface_entry.lsrk as an alias for shared/surface.lsrk. The combined
import collector needs the same alias or the writer needs the published
module name. The scratch check uses these three path adjustments only.
The processor spread is a sibling in our isolated check and a definition
in the combined root. No separate processor import is needed there.

### examples/reading/run.rs

The group now consumes all four modules. The published types handle the
numeric subset, descriptor requests and dealt return order. The Rust
runner still needs the following inputs to transfer the remaining work.

- GvProcessorBlock has no executor or set identity. The caller currently
  interns these into workload or uses distinct calls. Full TSV output
  needs the executor, held core and set, optional start/end cores, core
  histogram, changes, switches, capacity, two clocks, raw counter triples,
  thread totals and process and thread CPU time. Please publish companion
  rows for the indexed payloads, including presence flags and span lengths.
- GvProcessRecord retains the ranked result. It cannot reconstruct
  Sources::rows or Sources::hold. The provider needs allowed cores,
  ranking evidence, counter and affinity failure text and a release token.
- Dealt.turn and Returned exist under cfg(test) in src/ffi/pipelines.rs,
  outside the example. The readings return trace consumes the shared
  record under that test contract. Live submission needs the queue and
  worker completion interface for actual pipeline replies. GvCompileTurn
  has no driver feedback or stage flags. It cannot replace that interface.
- GvCacheOpen describes an open. The runner needs the separate envelope
  decoder and device trust, save and unread feedback from the queue and
  worker owners. The corpus manifest is still empty.

The group check writes fresh evidence under
`$CARGO_TARGET_DIR/vulkan_readings/evidence.json`. The combined runner
currently reads the checked-in snapshot in its staging tree. Please read
the fresh path for this group and pass EXACT3_BASE_SNAPSHOTS when staging
only vulkan/. The reduced checkout verifies the three vendored digests
from the snapshot. A full checkout compares bytes with the newest base
snapshot directly. The launch ABI now takes 20 words.

### examples/reading/private.rs

GvCacheOpen has enough information for the five operations in the Rust
module. It has no close tag. K keeps the established 3589 close request
separate and retains the file or directory token until acknowledgement.
The cache ABI now takes 18 words, with the directory and file in 16 and
17. The Unix adapter retains the Rust ownership object for the syscall.

The scratch integration with the path adjustments above built 108 units
from all 15 groups plus 32 shared modules, with 5,452 of 8,352 Lean sites
approved on each target. The independent source inventory passed. The
unmodified parent gate still fails on the workers paths quoted above.
