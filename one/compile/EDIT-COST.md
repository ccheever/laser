# Warm Ibex edits: the 100 ms target is still open

This is the isolated experiment for [LLP 0068.032.000](../../llp/0068.032.000-edit-cost.rfc.md).
It changes no normal compiler path or default unit sizes. The [raw evidence](edit-cost.jsonl)
records request-to-final-object times, native compile and link phases, memory and hashes.

On this Apple silicon Mac with Python 3.9.6 and Apple Clang 21.0.0, twelve unique edits
of the first NaN spelling in frozen Ibex `f3e78e5` gave these medians:

| Path | Edit ms | Saving versus baseline | Paired 95% bootstrap interval |
|---|---:|---:|---:|
| Checked bytecode, ordinary parts | 275.4 | — | — |
| Cached Clang prefix | 269.7 | 2.1% | -4.0–7.1% |
| Smaller units | 251.1 | 8.8% | 7.0–12.1% |
| Existing isolated session, smaller units | 212.6 | 22.8% | 12.3–28.5% |

The machine was shared. This final run had no concurrent tests launched by this lane.
The baseline invokes untouched `laser.py` directly with verified checked bytecode.
A separate unmeasured calibration build records its phases and must produce identical
object bytes. Prefix and smaller-unit standalone arms use the timing wrapper; every
standalone request is a fresh process, so its overhead counts against those experiments. The last reuses the existing research session, which
forks an isolated worker for each request, reloads inputs and checks compiler identity.
It adds no new compiler state cache or service. Its 196.7 ms startup is outside edit times;
about four edits amortize startup against the observed baseline savings. Parent RSS was
39,568 KiB; workers and Clang are additional. The raw records separately give the standalone
parent and maximum individual child RSS; these are not aggregate concurrent memory.

Changing the partition reduces native compilation work, but also changes the linked
object's layout. Every smaller-unit object was compared byte-for-byte with an empty-cache
build using exactly the same partition; session objects matched these too. Every prefix
object matched the ordinary partition's object. The real `s_num_text` entry returned the
new spelling after every edit. The smoke harness traps in unrelated Ibex externs, rather
than claiming to run the whole engine. It also tries a second edit to Infinity's spelling.

The smaller partition is the existing experimental `LASER_UNITS=2500,4000,16000,48000`
setting. It changes grouping, which functions can inline, and the amount of duplicated
code; neither runtime speed nor whole-engine behavior has been established here. Keep
that choice in research. Smaller units alone miss the 15% threshold. The combined session
is a measured partial gain (the interval establishes a saving but not a 15% lower bound); it still misses 100 ms, and these measurements do not justify
a production default or a runtime-performance claim.

The final no-change request took 164.3 ms with bytecode and 114.5 ms in the session.
A minimal optimized Clang compile took 25.1 ms. Five standalone compiler `--help`
requests took 60–97 ms. These are separate controls, not edits. The ordinary frontend,
Clang and relinking still contribute independently: calibration medians were about
53 ms in the frontend, 108 ms compiling and 25 ms relinking. Smaller units cut compilation
to 73 ms; the remaining startup and frontend costs still matter. First builds and the entire startup
cost are in the raw records; no compilation is prelaunched for an unseen edit.

**Withdraw the prefix cache.** It saves too little and keeps about 15.3 MB versus 0.49 MB
for ordinary parts and 0.41 MB for the smaller partition. More decisively, its dependency
manifest notices equal-time changes to an existing header but misses a new earlier nested
header. The regression reproduces a stale AST against a clean compiler. `prefix.py` remains
only as the explicitly withdrawn research reproduction; no ordinary compiler imports it.
A correct future design needs negative include lookups as well as content identities,
flags, tool and environment identities. Do not use this experiment to build a program.

To repeat on a disposable output directory:

```sh
python3 -B one/compile/edit_cost.py /path/to/frozen/ibex/s --out /tmp/unique-edit-trial
python3 -B one/compile/test_cost.py
LASER_CACHE="$(mktemp -d)" LASER_UNITS=2500,4000,16000,48000 python3 -B r/tests/units.py
```

The harness copies inputs, adds only the seven documented parenthesis pairs needed by
this old Ibex revision, and changes the original text afresh for each edit. Caches are
private per arm. The six orders of the first three arms repeat twice; the session is
inserted in each position three times. Bootstrap resamples paired rows 5,000 times with
seed 123. Different edits never cycle back through a cached object.

The [regression log](edit-cost-checks.txt) records completed checks. Regression checks cover shared-constant changes reaching caller units, preserved
timestamps, native answers and clean objects, rejected input and correction, machine
promises, compiler source and checker changes, a same-size equal-time native compiler
wrapper replacement, and EOF. They also preserve the prefix experiment's rejection.
The ordinary unit suite checks retained runtime checks and diagnostics. This work adds
no gate, no new syntax, and no changes to a consumer repository.

## Same-length text edits

[Observed] A second trial compared three isolated warm sessions on Apple silicon.
All used the ordinary front end and machine checks. The first compiled ordinary
parts. The second placed literal bytes in a separate unit and relinked. The third
reused one checked object template when the normalized code, data layout and
tool inputs matched. It copied the template and replaced only the unrelocated
literal section. This assumes a fixed SDK, toolchain and environment for the
session. It has no shared production cache.

| Run | Ordinary median | Relink median | Template median | Template below 100 ms |
|---|---:|---:|---:|---:|
| [First](data-results.json) | 225.64 ms | 153.65 ms | 88.758 ms | 12/12 |
| [Repeat](data-repeat.json) | 256.21 ms | 174.44 ms | 99.985 ms | 6/12 |

[Observed] Each run used twelve distinct edits of the three-byte NaN spelling,
rotating the order of the sessions. Timing covered a request through object
production, including the worker fork. Outside timing, every template result
matched both a relink and an independent empty-cache build of the same profile
byte for byte. A native caller checked both ordinary and template answers.
The repeat had a 912.861 ms outlier. Its controls took 183.739 ms for an embedded
zero, 296.787 and 153.184 ms for length changes and 227.651 ms for changing code
and data together. The last three required new templates.

[Observed] Template startup and the initial build cost 231 and 773 ms in
the first run, then 355 and 951 ms in the repeat. First-run parent RSS was
38,800 KiB and cache size was 986,795 bytes. The repeat measured 57,892
bytes of executable text against 57,868 ordinary, and 92,208 object bytes
against 92,104. These numbers do not measure application runtime.

[Inferred] Keep this path opt-in. The repeat missed the target on half
the edits even within the selected family. General editing remains open.

To reproduce with the same Ibex revision, build the blocks checker first.
The negative controls deliberately trigger diagnostics for invalid input,
a damaged template and a new header earlier on the search path.

```sh
(cd r/blocks && lake build)
python3 -B one/compile/data_trial.py /path/to/ibex-6s/s
```
