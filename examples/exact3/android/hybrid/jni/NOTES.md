# JNI integration

## For the lead

Keep the JNI
join.txt after the window group. It includes the original shared
handle, loans, envguard, measurer and wakebox definitions alongside
their APIs. The joined builder coalesces them and the lead UTF-16
decoder. Please use the group ledger for the eight source rows.
The joined package check installed the landed adapters in group order
and kept every original integration test file byte-identical.

Handle checks now guard Java longs before session, application, engine
and gesture dereferences. Only byte loans have a checked per-slot
generation and ticket. A Java long still holds a host pointer. Replacing
it with a durable handle would require a registry with the same lifetime
as the VM or a change to the Java allocation interface. No process-wide
mutable registry has been added.

The frame, diagnostic, paragraph, pending, arm, clock, packet and
abort APIs operate on provider-owned storage. JNI uses the joined
provider views. They do not supply dispatch for Session::boot or
the engine methods called by the Java exports. The direct handle API
checks admissibility but cannot replace pointer storage or release.

The motion owner supplies the frame, registration, commit and haptic
banks. Its outputs are projected on the active session. The JNI layer still keeps a persistent HybridGestureSession and
dispatches step_pointer, reorder_step_pointer and observe_style to
the owning GestureRuntime. Neither AhHandleCall nor AhVmLoan owns
that runtime or a long[] hit region. JNI requests one region from
the VM and borrows its initialized words.

AhAppRegistration and AhWindowHook select decode, construction,
boot and the single pre-open callback. The ready phase corresponds to the
published Arc. AndroidApp retains only that Arc.
The local adapter in oracle/window.py supplies this integration in
scratch until the window owner does. The remaining work needs the
Arc<ExactApp>, boot_in_app, install_jni, open_ibc_carrier and navigation
providers, plus a VM-owned waker reference. AhWindowHook returns
options and has no engine or carrier reference.

No new raw loan variant is needed for the byte and integer paths.
The JNI adapter executes the requested table calls. The raw tests
refuse replacements of both word read completions, both refusal
formats and the exception path after FindClass.

AhVmLoan has no four-double output kind. The existing JNI sample
controller handles the exact width and publication checks as requested.
The joined motion owner provides Engine construction, removal, advance,
is_active and sampled_value on the same handle. Only the opaque host
box and SetDoubleArrayRegion require foreign storage.

## Remaining ownership

* jni.rs still binds JNI symbols, coordinates engine entry, constructs
  the viewport and measurement arguments, dispatches domain methods
  and retains references. Its feature calls borrow the bytes supplied
  by the corresponding providers. Frame, error, alarm, HTTP and local
  call state remain behind their provider methods.
* clipboard.rs and dynamic_colours.rs rely on the effect and palette
  owners for queue contents, mount changes and palette equality.
  The shim borrows session objects and passes Java arguments. No real
  clipboard or device colour service has run.
* gestures.rs still turns JNI regions into pointer hit arrays, invokes
  gesture methods and flattens provider payloads. layout.rs still creates
  and drops engine boxes, passes timing and geometry to motion and
  invokes Java for the final sample. The adapter checks region widths
  from the pin. It does not run an Android display clock.
* raw.rs binds function tables, formats refusal context and owns the
  temporary C string. VM memory, native region copies and the final
  Java exception are host effects. tier2.rs retains the feature-gated
  invalidation call and shaper references. window.rs retains app and
  carrier construction, callback closures and navigation handoff.
* The JVM harness requires the Kotlin compiler and Android 36. The
  IME and bidi tests require APK builds and a device. Running the
  source guard for IME alone leaves the journey unreplayed.

## Reproduction

Run `./check.sh` for the isolated group and `./check.sh joined` for
the full package with the landed providers. The latter writes
`$CARGO_TARGET_DIR/android_hybrid/joined.json`. The group-only
reference and adapter expose the Android module under cfg(test) in
scratch and add probes. Only the separate joined run omits those
probes and uses the original integration files unchanged.

## December 16 verification

On 3214567e the unchanged tree passed 191 reference and 190 adapter
tests, 368 vectors, 35 bypasses and 39 directed changes. Both targets
approved 212 sites with 77 residual. The six original mutation samples
are pinned in oracle/original-sweep.json and oracle/sweep.sha256.

For jni.rs the same full check passed 192 reference and 191 adapter
tests, including 178 unchanged originals and 12 ignored in each suite.
It replayed 368 vectors, ten joined tests and one focused test, five
million generated comparisons, 37 bypass and Rust controls, 39 directed
faults and 280 sampled faults. Both targets approved 214 sites with
80 residual. K controls the scalar extent in both directions and
the mode 3 measurer sequence. The transfer borrows initialized Java
code units directly. GetStringRegion and NewString require VM storage.

Full check after gestures.rs on 3214567e passed 193 reference and 192 adapter
tests with 12 ignored. Both targets recorded 524 approved and 242 residual.
The harness checked 6 million-case comparisons, 368 vectors, 10 joined
and 2 focused tests, 41 bypass and stock controls and 39 directed edits.
The mutation reports have 318 refusals and 2 documented equivalents.

Full check after window.rs on 3214567e passed 194 reference and 193 adapter
tests with 12 ignored. Both targets recorded 535 approved and 242 residual.
The harness checked 8 million-case comparisons, 368 vectors, 10 joined
and 3 focused tests, 43 bypass and stock controls and 39 directed edits.
The mutation reports have 358 refusals and 2 documented equivalents.

Full check after raw.rs on 3214567e passed 195 reference and 194 adapter
tests with 12 ignored. Both targets recorded 557 approved and 253 residual.
The harness checked 9 million-case comparisons, 368 vectors, 10 joined
and 4 focused tests, 46 bypass and stock controls and 39 directed edits.
The mutation reports have 397 refusals and 3 documented equivalents.
A separate million region calls compared exact returned bytes, allocation
and release events, and JNI_ABORT against the original Rust functions.
The guard tests cover missing classes and pending exceptions, byte and
integer lengths, failed element access, null allocation, and failed
region operations. Only the VM table invocation and temporary ABI loans
remain in the raw adapter. This is the basis for complete at rung 2.

Full check after layout.rs on 3214567e passed 196 reference and 195 adapter
tests with 12 ignored. Both targets recorded 558 approved and 253 residual.
The harness checked 10 million-case comparisons, 368 vectors, 10 joined
and 5 focused tests, 47 bypass and stock controls and 39 directed edits.
The mutation reports have 397 refusals and 3 documented equivalents.
The dispatch file has two focused tests. The targeted sweep supersedes
its first report. A rustc -O host probe covers both orders of signed
zero. AArch64 also quiets the first signaling NaN when both arguments
are NaNs. The fixed selector preserved payloads across one million
maximum comparisons. The generated VM stream still checks byte regions.

Full check after jni.rs on 3214567e passed 198 reference and 197 adapter
tests with 12 ignored. Both targets recorded 739 approved and 373 residual.
The harness checked 11 million-case comparisons, 368 vectors, 10 joined
and 8 focused tests, 49 bypass and stock controls and 39 directed edits.
The mutation reports have 410 refusals and 3 documented equivalents.
Joined package passed 179 with 12 ignored and rejected 14 provider bypasses.

Full check after gestures.rs on 3214567e passed 199 reference and 198 adapter
tests with 12 ignored. Both targets recorded 842 approved and 459 residual.
The harness checked 11 million-case comparisons, 371 vectors, 10 joined
and 8 focused tests, 49 bypass and stock controls and 39 directed edits.
The mutation reports have 410 refusals and 3 documented equivalents.
Joined package passed 184 with 12 ignored and rejected 31 provider bypasses.

Full check after window.rs on 3214567e passed 200 reference and 199 adapter
tests with 12 ignored. Both targets recorded 849 approved and 459 residual.
The harness checked 11 million-case comparisons, 371 vectors, 10 joined
and 8 focused tests, 54 bypass and stock controls and 39 directed edits.
The mutation reports have 410 refusals and 3 documented equivalents.
Joined package passed 185 with 12 ignored and rejected 36 provider bypasses.

Full check after raw.rs on 3214567e passed 200 reference and 199 adapter
tests with 12 ignored. Both targets recorded 849 approved and 459 residual.
The harness checked 11 million-case comparisons, 371 vectors, 10 joined
and 8 focused tests, 61 bypass and stock controls and 39 directed edits.
The mutation reports have 410 refusals and 3 documented equivalents.
Joined package passed 185 with 12 ignored and rejected 36 provider bypasses.

Full check after layout.rs on 3214567e passed 200 reference and 199 adapter
tests with 12 ignored. Both targets recorded 855 approved and 459 residual.
The harness checked 12 million-case comparisons, 371 vectors, 10 joined
and 10 focused tests, 66 bypass and stock controls and 39 directed edits.
The mutation reports have 450 refusals and 3 documented equivalents.
Joined package passed 186 with 12 ignored and rejected 43 provider bypasses.
