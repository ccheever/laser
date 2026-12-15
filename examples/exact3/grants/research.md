# Grants port observations

The service grammar has 15 direct cases. Removing its alphabetic requirement
failed test_gr_service_type in all three arms. Lean approved 16/16 sites.
The first link failed with ld64.lld "unknown target arm64e.x1-macos" on
the default SDK. The installed 26.5 SDK works. Apple ar rejected rcsD,
so the harness compiles the generated C directly. Running rustc outside
the reference checkout selected 1.94 instead of 1.100.1 (E0514).
Use the reference toolchain and disable Cargo cross-crate LTO for a
separately linked oracle. No checks or K runtime guards are disabled.

Direct rustc linking then returned E0463. Cargo now links the locked
test-only manifest against generated bindings. All 4,096 seeded cases matched.
