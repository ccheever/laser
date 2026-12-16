# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/loopcode442.txt, SHA-256 d3e7126efb273a3669ffd8129802a65dc5dc949f1b1b600e96b7d3d6c975358f

**Request 90 (`test_cmd`)**
- Preserves raw `NAME STATUS VALUE` rows, v2 zero-status failure rows (`o3_success`/`checked_success: true`, no `*_status`), and v3 single-arm isolation, while marking nonzero ABI statuses as returning no value.
- Concrete regression risks:
  1. Adding `{arm}_status` to v2 trap rows alters the frozen v2 schema (`LLP 0043.026.002`), and emitting `o3_success`/`checked_success` inside the arm loop changes JSON key order.
  2. `if *arm == "native-o3"` silently maps any future native arm to `checked_success`.
  3. Tests miss text-mode `(..., no result)` formatting, `LASER_FAIL + N`, and the status `99` overlap.

**Request 91 (`build_cmd`)**
- Scopes `ir_hash` to each artifact's module and build stage, matching the JSON report on cache hits.
- Concrete regression risks:
  1. Appending `, ir_hash=...` to the `provenance:` line breaks any consumer parsing `lsri_hash=` to end-of-line.
  2. Tests cover only single-module `--lean --emit-abi`, leaving `--emit-inline-header`, `tier1-only`, and multi-module `cmd_build_program` unverified.
