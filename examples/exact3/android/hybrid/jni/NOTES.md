# JNI integration

## For the lead

No change to the shared declarations is needed. Keep the JNI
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
