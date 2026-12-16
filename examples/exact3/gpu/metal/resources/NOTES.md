# Resource group handoff

Stage join.txt in order together with the lead's shared.lsrk, rows,
arena_ops, gm_directory, gm_objects, gm_keys and gm_order. The host
uses the generated gm_callbacks pipeline delivery bindings. The queue's
gm_counts and the native group's gm_scope bindings are used through
their existing loans. The resource overlay converts the validation
producer and archive consumer in scratch. The group never modifies the
original crate or the lead's files.

## For the lead

* Libraries and pipeline stages need a device-owned registry loan. Give
  staging the registered shader and layout bytes, stage entry UTF-8 spans,
  library retain indices, vertex slot indices, workgroup dimensions and
  the variant seal in the same registration order. GmPrepared.stages,
  GmPipeline.stages and GmComputeState.slots are indices. No accessor
  maps them to the queue's borrowed BakedMetalVariant or native library.
  The vendored manifest accepts encoded records. The current staging
  input is a borrowed Rust object. A vertex-layout digest operation over
  device vertex rows is needed alongside that loan.
* GmStaged.objects and .archive and GmPipelineWork.prepared refer to
  invocation-local arenas. Export a queue-owned commit and abort interface
  for both staged spans, the prepared descriptor and its error text and
  pending receiver by token. The caller currently retains typed payloads
  and receivers between synchronous K calls. The group cannot return an
  Arena to the host or keep a borrowed descriptor alive across callbacks.
  GmArchiveState carries no file lifetime or registration epoch. Collection
  invalidation and the loaded archive remain with the archive owner.
* gm_order_find and gm_collection_key address one u32 byte slice. A
  segmented key loan would let registrations or packed archive keys larger
  than u32::MAX bytes be searched without a single aggregate allocation.
  These sizes and allocation failure during projection remain unverified.

## Indirect transfer loan

The frozen GmIndirect.count and GmRequest.start and .count stay u32.
The private GmResourceScan advances windows without truncating the Rust
slice length. The submission carries a GmTransferBatch for its cursor.
The arena is private to a call. The transfer's existing retained vector
supplies buffer tokens, and its other fields stay with the transfer
owner. One host encoder loan spans the windows. No schema change needed.
