# Render and compute stage lengths

The pin uses a separate validity flag for each stage. A pipeline change
must request another upload even when all the lengths are unchanged.
A binding change of the same length needs no extra upload. The K
implementation stores the flag in word 31 of a 32-word mutable loan.
This keeps the 31 lengths and validity together, with no heap allocation
or private Rust copy of the decision. The host still owns references to
the buffers, the stage metadata, packing and the SDK encoder.

## Differential and live checks

The two 32-visit traces prepend the original 209 observations. They
exercise resets, repeated bindings, zero, full-width lengths and missing
sizes slots. The reference extracts the actual branches from compute.rs
and render.rs. The nine K tests passed on optimized native, ASan with
UBSan and Pilot. The Rust probe compared 196,608 stage visits against
the extracted logic, including all 31 lengths and the validity word.
All 37 invalid loans or arguments left storage unchanged. The joined
wasm32 module matched all 64 trace visits and refused the same 37
invalid inputs. Three independent edits to omit pipeline invalidation,
binding or upload each failed the probe's upload assertion.

The [case manifest](oracle/cases.json) requires successful K calls for
each of the four compute and 27 parity tests defined in those files.
Three compute cases and 22 render cases pass through both cache and
length operations. The remaining compute case checks preflight.
The five transfer cases check texture copies. The three additional
presentation ordering tests compiled into the parity binary belong to
transfers. The support module has no independent test case.

A first attempt to omit a compute length update still passed
`metal_vs_wgpu_integer_compute_indirect_dispatch_and_read_buffer_parity`.
This is a gap in the readback test alone. Substituting four bytes for
the binding instead failed that test and the render case
`parity_packed_buffer_uploads_and_steady_belt` with differing bytes.
The independent stage probe catches the original omission. The group
verified 15 targeted refusals. All 40 sampled mutations were refused
by the replay, with zero timeouts. The [proof](oracle/pass-proof.json)
pins the compiler, Exact3 and 15 inputs including the saved edits.

## Timing and memory

Each process visited three stages for 16 events over 8,192 frames.
The stock arm uses the extracted pin. The K arm uses the same Rust
adapter as the joined visitors. Both counted 107,626 uploads over
393,216 visits and returned checksum 638349996514422377. Each comparison
discards one warm-up pair and alternates the order of seven measured
pairs. RSS is process peak in bytes from wait4 on macOS.

| Workload | Arm | Median elapsed ns | Median peak bytes |
|---|---|---:|---:|
| [Stage decisions](oracle/size-baseline.csv) | Rust | 2,118,667 | 1,966,080 |
| Stage decisions | K | 2,471,917 | 1,966,080 |
| [Stage noise](oracle/size-noise.csv) | Rust A | 2,131,834 | 1,966,080 |
| Stage noise | Rust B | 2,129,208 | 1,966,080 |
| [Four compute tests](oracle/compute.csv) | Rust | 470,031,166 | 50,659,328 |
| Four compute tests | Joined | 486,525,750 | 50,511,872 |
| Compute noise | Rust A | 491,032,208 | 50,593,792 |
| Compute noise | Rust B | 467,486,334 | 50,626,560 |

The isolated K median was 16.7% slower. The full compute suite includes
process startup, all joined adapters and real GPU work. Its 16.5 ms
median difference was smaller than the 23.5 ms difference between
the two stock labels. This run cannot attribute a GPU slowdown to K.
Other checks shared the machine.

To reproduce the compute measurement after the joined build, run from
the parent directory. This reuses the release registration driver with
the test target and expected count changed. Each executable runs all
four unchanged cases serially for every sample.

```sh
sed -e 's/registration/compute_parity/g' -e 's/5 passed/4 passed/g' \
    -e 's/label, 5/label, 4/g' \
    -e 's/root = Path(__file__).resolve().parents\[2\]/root = Path.cwd()/' \
    validation/oracle/measure_registration.py >"$CARGO_TARGET_DIR/measure_compute.py"
python3 "$CARGO_TARGET_DIR/measure_compute.py"
```
