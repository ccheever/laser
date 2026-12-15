# LLP 0038, Itemization job — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-Itemizer.lDFldV/panel/itemjob.txt, SHA-256 4924af43f9ececa07a575442ef434bc086b57a4778045edbfaf276cd46b57ed6

**Recommendation: Revise the experiment and LLP 0038 addition. Keep shipping Rust.** The port establishes a useful ownership boundary, but the preliminary results identify substantial costs that the proposed consolidation only partly addresses.

### Ownership and K ergonomics

K owns span progression, request selection, reply acceptance, stitching decisions and split masks. Rust still determines which facts K sees, discovers malformed lookahead, performs segmentation and coordinate conversion, controls scheduling, and constructs and publishes runs. Describe this as ownership of the itemization state machine. Even completion depends on Rust successfully consuming the final mask and gathering output.

The small K functions, explicit mutation and allocation guarantees work well. The flat job record obscures which fields are live in each phase. Positional `a,b,c`, repeated integer conversions and manually synchronized tags make mistakes difficult to review. Introduce named service wrappers, generate protocol constants from one definition, and document phase invariants. No language change is warranted.

### Correctness and cancellation

The coordinate conversions appear consistent. Compacted starts are window-relative cells, `first/stop/cell/until` are absolute cells, `at/target/resume/through` are span-relative bytes, and reply endpoints are request-relative. Document the separate boundary-table origin, especially when segmentation restarts inside a grapheme.

The oversized-grapheme path correctly distinguishes inspected bytes from covered bytes. Same-font stitching is appropriately restricted to the first reply of a subsequent request. The 708 discharged safety sites provide useful evidence within the trusted-driver contract. Incorrect host flags, stale rows and mismatched coordinate origins remain outside that assurance.

Numeric cursors and Rust-owned replies support cancellation cleanly. Clarify that native loans expire on return while Rust borrows can survive suspension. Verify cancellation at every pending poll with outstanding replies, owned boundary tables, partially emitted runs and gathering in progress. Check destruction, absence of publication and subsequent arena reuse.

### Performance and consolidation

The preliminary concern extends beyond tiny inputs. Public `early` is 40.3% slower than prior, and scheduled `brackets` is 26.3% slower. Future size increases 120 bytes against prior without measured heap savings. Five pairs during concurrent builds cannot establish final rankings.

Combine count and first reply where charging permits. Preserve zero-answer handling and bounds construction before the first charge. Skip mapping when validated coverage reaches span end, including oversized tails, while still rejecting surplus replies. For `early`, 119 emissions across 14 requests suggest greater opportunity in combining mapping with first emission. Benchmark bounded, credit-aware processing of multiple replies and eliminate unnecessary grapheme searches and font comparisons.

The native Rust controls fairly measure deployable alternatives. Add a Rust implementation of the identical event protocol to isolate interface costs. Retain optimized native Rust as the adoption benchmark.

Test nonzero span origins, interior-grapheme style splits, overflowing endpoints, surplus answers, refusal precedence, protocol misuse and all starting work balances. Require the planned two-link paired comparisons and affirmative parity on every primary workload before adoption.
