# Haptics

## Friction

* Native linking on macOS 27 failed on libSystem.tbd with “unknown architecture” for arm64e.x1-macos. The native tests now pass with a scratch Clang launcher that uses the active SDK and Apple linker. Laser could select the SDK-compatible linker directly.
* The first hook replay used positional Boolean arguments. LSR0108 required labels for adjacent same-type operands. The generated tests now spell out universal and selected. The names disambiguate the call.
* In an arena append, inline “fail 1” produced “use an explicit return, binding or assignment”. I used an unpublished frame status for storage refusal. A typed early exit across several writers would avoid a sticky flag.
* Arena growth during validation retry needed the new total length in `validation.fill(as_u32(-n),0)`. Passing the extra length left too little space. An explicit resize operation would make the distinction clear.
* Wasm memory growth invalidated the first typed-array result view. The JS check now creates a fresh Uint8Array after each K invocation. A generated caller that refreshed views would avoid a false negative.
* A borrowed arena cannot be converted with `buf.as_slice()` in the error writer. The compiler reports LSR1003 and requires a local owner. I kept the per-byte copy. A read-only span of a borrowed arena would allow the same append helper here.

## Update 7

No compiler limitation blocks an assigned K body. The old plan projection
request is resolved. The group now uses the lead's cue declaration.
The archive has 1,031 approved sites, up from 1,030 in the previous
recorded release. The edited parser now borrows unescaped string spans.

## Combined build

The lead's default 12-group build fails with LSR0102 at joined line
26796 for `base_toml_get` and eight further diagnostics. Removing haptics
leaves the same errors. [NOTES.md](NOTES.md) describes the tested
one-reader fix for the lead. The standalone haptics build passes.

## Integration gate

The unmodified reference and the linked tool fail the same test at
`apple/tool/src/ratchets_tests.rs:119:51`. Reproduce in the reference with
the lane environment and an isolated target directory.

```
cargo test --offline --locked -p exact-apple-tool --lib -- --exact ratchets::tests::a_proxy_far_above_earlier_readings_passes_and_remains_in_the_result --test-threads=1
Swift has 23066 lines, ceiling 23000; reduce its source
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 467 filtered out
```

The ceiling and Swift sources are outside the three assigned files.
No compiler capability is blocking a K body. The linked test failure
keeps the group below rung 3.
