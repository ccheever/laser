# Apple gesture session report

The assigned file, apple/src/gestures.rs (1,500 Rust lines), is partial
at rung 2. No other files or Rust test rows belong to this group.

| Highest rung | Files | Rust lines |
|---|---:|---:|
| 1 | 0 | 0 |
| 2 | 1 | 1,500 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

K owns event selection, queue grants and publication, independent drains,
detach, motion requests, style guards, row order and viewport checks.
The motion implementation is vendored K. Rust still owns typed event
storage, allocation and release, pointer projection and part of the
invocation sequence. The frozen ABI cannot hold variable-length payloads
in a shared public record. No whole-file completion is claimed.

On compiler 91ed8193 the release join had 108 Lean approvals and 73
residual checks. All four replay backends passed 187 cases each. All
179 adapted observations matched Rust and 12 sampled faults were refused.
Five focused session cases and one image consumer passed.

The full Cargo check exits nonzero. Session passed 80 and failed two
source checks. Inputs passed 58 and ignored two. The image gesture ABI
test passed separately. Six None arguments to a bool parameter and a
conflicting borrow prevent the unchanged image lib tests from compiling.
Both Swift failures reproduced on stock. The Swift total is 23,066
against a ceiling of 23,000 and ModuleCarrier.swift contains static var.
These files are outside the group. Rung 3 remains blocked.

The median for 1,000 detent transactions was 533,930,250 ns and 2,818,048
bytes peak RSS for stock, 1,320,521,541 ns and 2,965,504 bytes for K.
The shared host was busy. See baseline.json for seven pairs.

The repository npm gate timed out in 94.72 seconds. Its four checks
passed individually, including 22 budget tests and 2,028 references.
The compiler workaround and other failures are documented in research.md
and the lane's BLOCKERS.md. The check uses a pin-specific scratch join
to lower five unsigned remainders without changing the vendored files.
