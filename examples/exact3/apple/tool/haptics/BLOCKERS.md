# Haptics

## Friction

* Native linking on macOS 27 failed on libSystem.tbd with “unknown architecture” for arm64e.x1-macos. The same test passed with SDKROOT selected from the CLTools macOS 26 SDK for Laser alone. I would like laser test to discover the compatible SDK.
* The first hook replay used positional Boolean arguments. LSR0108 required labels for adjacent same-type operands. The generated tests now spell out universal and selected. The names disambiguate the call.
* In an arena append, inline “fail 1” produced “use an explicit return, binding or assignment”. I used an unpublished frame status for storage refusal. A typed early exit across several writers would avoid a sticky flag.
* Arena growth during validation retry needed the new total length in `validation.fill(as_u32(-n),0)`. Passing the extra length left too little space. An explicit resize operation would make the distinction clear.
* Wasm memory growth invalidated the first typed-array result view. The JS check now creates a fresh Uint8Array after each K invocation. A generated caller that refreshed views would avoid a false negative.
* The shared plan projection omits PLAN_HAPTIC_KINDS. A local K alias checked against the vendored plan table keeps the combined graph building. NOTES.md asks the lead to include the original constant.

## Update 6

No compiler capability holds back any of the 1,005 assigned lines.
Private K records, arenas and a borrowed text window cover the typed
manifest conversion. The projection request in NOTES.md has a working
stand-in. There is no unfinished source file needing a compiler reproducer.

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
