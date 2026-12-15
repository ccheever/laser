# Monitor requests and history

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Interop
**Author:** Codex
**Date:** 2026-12-15

[observed] The original machine fixture, load updates, missing files and additional rounding, Unicode, high-exponent, invalid and saturation examples give exact field bytes and numeric bits. The [Rust harness](oracle/harvest.rs) records all pixels through a rolling digest and compares request bytes from a local Unix listener. Its extra 125-sample trace wraps the ring. The seven original tests include actual keyboard cancellation, timers and graph frames. The headless plan and PPM compare byte for byte. The Linux Wayland path is unexecuted on macOS. Rust supplies the build directive and CLI refusal vectors. The captured host effects cover success and two CLI refusals. Compiler and filesystem failures have only protocol checks.

[observed] A 243-word array holds two raw floating-point series and three state words. A bit per graph replaces drawn counters. A refused draw preserves both bits. The first adapter allocated 24,960 bytes even for an unchanged picture. A zero-capacity probe now leaves the dirty bit set until the destination has been allocated. The 60 replay checks and seven original tests passed after this change. The host reads the requested paths as UTF-8 with missing files mapped to empty text. K chooses fields, formatting, reply type, header iteration, body interpretation and publication. The adapter performs reads, writes, threads and callbacks, owns the Rust Value representation and renders system errors.

[observed] Base 003 supplies decimal parsing, digit output, hex digits and Unicode. Joined portable source removes the import and public record qualifiers from scratch copies. panel_rounded supplies Rust precision-zero formatting including ties, signed zero and large integral values. panel_trim retains Unicode whitespace semantics. The local panel_build, panel_main and panel_host request protocols bridge incomplete Contract, Plan and Exact Linux interfaces. Frozen interfaces are vendored. No K Exact Linux host was available.

[inferred] Measure picture allocation with dirty checking before giving the adapter production consideration. The [encoding samples](oracle/baseline.txt) cover only the string function. They cannot establish integrated parity. Retain Rust. No language change is proposed. The host-operation pattern in WORKAROUNDS 17 sufficed. The lane prohibits independent reviews.

## Paired samples

[observed] [Raw samples](oracle/baseline.txt) are nanoseconds per batch on macOS arm64. The driver uses optimized Rust for the measured crate and a release Lean K build with Clang at O3 and contraction disabled. Shared dependencies retain the Cargo test profile. The equality assertion precedes the warmup. A separate metered executable reports requested heap bytes and allocation calls, including growth. These are cumulative costs, excluding stack use and peak RSS.

| Workload | Rust ns/call | K with adapter ns/call | Paired change | Median interval | Rust control noise |
|---|---:|---:|---:|---:|---:|
| encoded before | 6,450.8 | 1,237.4 | -80.5% | -81.8% to -80.0% | 4.8% |
| direct before | 436.4 | 1,232.7 | +167.3% | +153.2% to +183.1% | 6.5% |
| encoded | 7,169.3 | 536.5 | -92.6% | -92.8% to -92.2% | 4.6% |
| direct | 490.5 | 544.2 | +10.2% | +2.9% to +12.3% | 0.6% |

[observed] After one warmup the test alternated execution order for 13 pairs. Columns show marginal medians, median paired percentage change, the third and eleventh ordered paired changes, and the median absolute difference between the Rust control and Rust as a percentage. The interval has about 97.8% coverage for a continuous median with independent samples. Shared-machine contention and serial correlation limit that interpretation.

[observed] The [first run](oracle/before.txt) validated every byte before escaping. The revision skips ASCII decoding and tracks the end of each validated multibyte scalar. A short loan still checks the complete input before refusing capacity. The shipping encoder requests 423 allocations totaling 2,200 bytes. The matched Rust encoder and K each request one 960-byte buffer. K beats the shipping implementation but loses to the direct Rust loop. This measures encoding only, without a display or socket.
