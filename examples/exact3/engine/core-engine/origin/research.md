# Origin study

## Baseline

The workload is 1,048,576 updates of the dark preference from a deterministic
1,024-bit stream. Compare elapsed ns for the entire loop on one thread,
alternating order with one warmup pair and seven retained pairs. Count actual
transitions. The Rust executable includes the unedited method on an isolated
host field, compiled with rustc -O. The K arm uses release static bindings.
This measures the call boundary as well as a compare and a store. Neither
method allocates. The reported peak RSS belongs to the joint process.

First run of `./check.sh bench` on Linux x86-64 gave 512001 transitions
per arm every time. Combined high water was 11520 KiB. These raw ns are
too noisy for a speed claim. In six pairs the K path took longer.

| Rust | K |
|---:|---:|
|1278609|3272393|
|1267132|2299642|
|2901476|2375056|
|1268584|5272294|
|1229165|2150028|
|1225850|2270398|
|1205279|2211069|

## Clock

The invalid and ended cases differ in whether they append a turn. A cutoff
of zero is legal. The data owner executes a batch, and may give back a halted
result with the same due time. K retains the first refusal and stops a
non-progressing refusal. The public trace measures final time and verdict.
Private replay also supplies stopped batches that the small fixture never
produces. Session advance and the bounded firing implementation belong to
core-plan and data respectively. This group only requests those operations.
