# Native capture release follow-up

[inferred] This deterministic native surrogate tests the preregistered
[follow-up plan](../FOLLOWUP-PLAN.md), not a Laser implementation. It uses C++17
`std::shared_ptr`, explicit unlinking, no collector, and Python standard library
observers. The runner requires clang with ASan/UBSan and launches one child at a
time. Run on the assigned measurement host:

```sh
python3 capture_release/run.py --output /absolute/new/capture-release.json
```

The output must be new; overwrite is refused. `CXX` may select a compiler
executable (default `clang++`). Builds stay in ignored `build/`. The flags are
`-std=c++17 -O1 -g -fsanitize=address,undefined
-fno-sanitize-recover=all -fno-omit-frame-pointer`. Every launched child has its
command, PID, exit, timeout status and stdout/stderr recorded. Successful probe
stdout is stored once as decoded `stdout_jsonl`. Timeout kills and reaps only
the recorded child. Wall time is a watchdog, never a scheduling input.

[inferred] The native graph is application → listener → capture → application.
`Capture` is a callable closure object with its own `operator()` and a strong
application field; delivery invokes that object, without type-erasing it into
`std::function`.
An operation holds a listener while subscribed and separately owns backing and
a token containing a borrowed slot address and generation. Close clears slot
and operation listener ownership and unlinks listener → capture. Outside
application ownership is explicitly dropped before reclamation checkpoints.
An active invocation copies its capture onto the stack; close detaches the
operation while that invocation retains the application until return. The slot
is a stable fixture object that outlives every token. The raw token → slot
pointer is a borrowed registry lookup, not a strong ownership edge;
`token_registry_application_lookup` records that separately from
`operation_application_path` (the actual operation → listener strong path). Single-threaded scripted
completion order is the serialization assumption; no cross-thread guarantee is
claimed. Updates replace actual strong captures while subscribed; weak
instruments prove replaced captures expire immediately.

[inferred] Native evidence consists of matched actual `new T`/`delete T` and
`new unsigned char[]`/`delete[]` events, destructor events, checkpoint counters
replayed independently by Python, and non-owning weak instruments. Factory
allocation records occur after construction; deallocation records occur after
actual deletion. Counters are changed only there, never zeroed on close.
Instrumented heap bytes include `sizeof(App/Listener/Capture/Operation/Token/
Backing)` and separately allocated app (4096), capture (1024), and backing
(2048) payload bytes. Embedded payload-owner members are included in enclosing
`sizeof`, and their arrays counted separately. These are requested tracked
bytes, not whole-process memory: shared-pointer control blocks, allocator size
classes/headers, sanitizer overhead, strings/maps, event buffers, stack and
other instrument allocations are untracked. The operation wrapper remains
owned by the host fixture until drain; its token/backing die at retirement.
Weak observers are test instruments only, not a proposed Laser API.

[inferred] `capture-release-public-v1` compares lifecycle order, notification
counts, and generation-fenced entry under fixed host completion order.
`capture-release-native-lifetime-v1` separately checks cycle presence while
subscribed, replacement release, operation detachment, application destruction
before drain (or by active callback return), readable backing until retirement,
and complete tracked baseline after drain. This separation follows
[LLP 0001.003 §3.2](../../../llp/0001.003-fire-toolchain.spec.md#32-the-trace).
Backing reads calculate a checksum from the owned byte array. A missing owner
is reported without deliberately dereferencing freed memory; a coincidental
sanitizer crash is never sufficient to detect a control.

[inferred] Seven candidate cases cover success; cancellation with delayed
completion; close before completion; stale completion after generation reuse;
close inside an active callback; refused cancellation and cleanup while host
work continues; and 32 create/update/close/drain rounds. Every round makes three
capture updates. Cancellation/refusal is a scripted host outcome; retirement
is a later explicit completion. The refusal case still logically closes and
detaches application state while preserving pending backing.

[inferred] Four controls plant distinct defects. `gated_retained` breaks the
application cycle but retains operation → listener → capture → application.
`unbroken_cycle` detaches the operation but leaves the application cycle.
Both must preserve correct public notifications and fail native retention
observations. `premature_backing` frees backing at close, detected by native
lifetime and subsequent host reads. `no_generation` routes an old completion
through the replacement slot, caught at the forbidden callback entry. The
missing-generation control retains the closed check; it isolates stale delivery.
The runner runs each control only in its designated case: the two retention
controls and premature backing in close-before-complete, and missing generation
in stale-reuse. This is not a full control × case matrix. Reused-slot observers
follow the new registration after the old registration's after-close checkpoint;
the cycle control is therefore intentionally observed and cleaned without reuse.
All control failures are observed before `test_cleanup_begin`; only then may
weak instruments temporarily lock deliberately leaked applications to break
their cycles for a clean sanitizer exit. Cleanup cannot retroactively pass a
failed observation.

The JSON schema `laser.capture-release.v1` has top-level `candidate_pass`,
`all_controls_detected`, source SHA-256 hashes, host/compiler metadata,
`children` with raw evidence, and `cases` with independently computed failures
and checkpoints. A control counts only with a healthy child and its designated
invariant failure; retention controls additionally require `public_pass`.
The runner exits zero only if all seven candidate cases pass and all four
controls are detected. No measurements are asserted in this source README.
