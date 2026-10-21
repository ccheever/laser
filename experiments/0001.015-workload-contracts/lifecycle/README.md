# Lifecycle contract surrogate

[inferred] This experiment tests an explicit owner around a native C++ libcurl
adapter and a separate Python delayed-completion host model. Laser has no compiler;
none of this executes Laser, proves a Laser static check, measures agent
productivity, or establishes a Laser speedup. The experiment plan is
[PLAN.md](../PLAN.md). The design proposals under test are
[LLP 0001.002 §8.3](../../../llp/0001.002-fire-language.spec.md#83-borrows-are-second-class-the-one-rule),
[§8.8](../../../llp/0001.002-fire-language.spec.md#88-resources), and
[§11](../../../llp/0001.002-fire-language.spec.md#11-async-tasks-and-cancellation),
with the curl workload described in
[LLP 0003.032](../../../llp/0003.032-network-infrastructure.research.md).

Run from this directory with Python 3.9+, clang++, system libcurl headers/library,
and `curl-config` already installed:

```sh
python3 run.py --output raw.json
```

The runner builds `build/curl_lifecycle`, then runs cases sequentially. Default
build flags are `-std=c++17 -Wall -Wextra -Werror -O1 -g
-fsanitize=address,undefined -fno-sanitize-recover=all -fno-omit-frame-pointer`, plus the installed
`curl-config --cflags --libs` output. `CXX` may name another compatible compiler.
`--no-sanitize` explicitly requests `-O2` without sanitizers; there is no silent
fallback. The exact argument vectors, compiler and runtime libcurl versions,
PIDs, statuses, timings, source SHA-256 hashes, and host information are in JSON.
No packages are installed. Each subprocess has a timeout; timeout cleanup kills
only its recorded PID. The HTTP server lives in a joined thread in the runner,
not an untracked daemon process. No environment, host service, signal handler,
or process-wide networking setting is changed. libcurl global initialization
and cleanup occur only inside the short-lived native child.

## Predeclared fixtures and cases

The expected payload is constructed in Python independently of the C++ callback.
The native executable receives only an HTTP URL, mode, and output path; it never
receives expected bytes or an expected digest. The runner compares the entire
accepted byte stream directly with the original Python fixture and also records
digests. HTTP write boundaries and curl callback boundaries need not coincide.

| Fixture | Bytes | Construction |
| --- | ---: | --- |
| empty | 0 | empty body |
| one_byte | 1 | `a7` hex |
| boundary_4097 | 4,097 | `00..ff` repeated 16 times, then `7f` |
| binary_65810 | 65,810 | `00..ff` repeated 257 times, then `00`, ASCII `lifecycle`, `ff 0d 0a`, ASCII `EOF!`, `00` |

| Curl case | Required observation |
| --- | --- |
| resume for each of the four fixtures | exact payload; for nonempty bodies, one initial pause and matching redelivery |
| cancel while paused | logical close, zero application deliveries, explicit detach/cleanup |
| close then unpause | foreign callback suppressed; zero application deliveries; write-error completion |
| close on first redelivery | one application invocation; exact payload prefix; logical close; write-error completion |
| accept-before-pause control | callback safely appends bytes before returning PAUSE; only the exact-payload assertion must fail |

Every nonempty transfer first returns `CURL_WRITEFUNC_PAUSE` without accepting
bytes, except the intentionally broken control. A diagnostic copy records the
paused chunk; the first redelivery must contain that exact prefix. The runner
checks accepted output independently, so a matching pause copy cannot conceal
missing or duplicated output. Unpause happens on the same thread outside
`curl_multi_perform`. A flag counts callbacks entered before `curl_easy_pause`
returns; whether that happens is an observation, not an assumed timing order.
The close-on-redelivery case records whether its invocation was synchronous.

Close gates application delivery immediately. Already-entered application work
may finish. A foreign callback offered after close returns zero without invoking
application work. The adapter keeps its fixed backing and callback metadata
alive through remove and cleanup, then releases it. The now-empty multi handle
is driven three times before cleanup; no write callback may occur after detach
through cleanup. This tests the particular HTTP adapter, not arbitrary foreign
callback quiescence after any cleanup call. A paused cancellation does not invent
a curl completion message: removing the handle halts the transfer explicitly.

The server binds only `127.0.0.1` on an OS-selected ephemeral port. Redirects and
proxies are disabled, HTTP/1.1 is selected, and the executable rejects URL
arguments outside the literal loopback prefix. No external network is used.
The first callback's pause and explicit operation calls drive order; there are
no sleeps used to select callback ordering. A ten-second transfer timeout and
watchdogs are failure bounds, not schedule barriers or latency targets.

## Separate delayed-completion model

`host_model.py` defines a host that retains a submitted payload lease and
16-byte completion metadata until explicit completion, regardless of close or
cancel. Its model-wide limit is 96 bytes. Each of 32 candidate cycles:

1. Submits a 64-byte lease to slot 0, then logically closes and requests cancel.
2. Requires all 80 bytes to remain retained. Refuses reuse of occupied slot 0.
3. Refuses a 32+16-byte operation at slot 1 because retained total would be 128.
4. Completes the old operation and requires zero retained bytes.
5. Reuses slot 0 with a new generation, rejects an old queued notification,
   then completes the open operation with exactly one application delivery.

The independent audit observes the host's outstanding tokens and adapter's
lease/slot state, retained sum, and delivery identities. It detects four matched
negative controls on the same schedule: freeing/reusing on close, delivering
closed completion to the application, omitting generation validation, and
excluding closed flights from admission accounting. Controls mutate policy;
all memory remains valid Python objects. No normal case intentionally performs
C/C++ undefined behavior. The native duplicate-accept control also remains
within the preallocated backing and runs under the same sanitizers.

The model's delayed completion and byte budget are declared assumptions. They
are **not** claims that libcurl retains application buffer leases after removal,
that a curl transfer has the model's completion API, or that the 96-byte budget
bounds curl's memory.

## Assertions, results, and limits

`raw.json` contains `curl_cases`, `model_cases`, command/PID records, versions,
source hashes, and descriptive timings. Each case includes `passed`; curl
cases include named assertions, counters, exact-output digests and byte counts.
A negative control is successful only when its specific oracle violation is
detected. Any failed candidate, wrong/missed control detection, native crash,
sanitizer failure, timeout, build failure, or unjoined server causes exit 1.
There is no throughput threshold and timings do not decide correctness.

Native retained-byte accounting reports `sizeof(Operation)`: the fixed
131,072-byte output backing, `CURL_MAX_WRITE_SIZE` paused diagnostic backing,
and callback state/counters. It is a conservative fixed-capacity design, not
an allocation optimization. It remains allocated across logical close until
cleanup returns and the operation owner is deleted. Counts exclude allocator
bookkeeping, executable code, runner/server memory, and **all curl internal
allocations**. `paused_bytes` is an observed offered chunk requiring redelivery,
not a measured or proven upper bound on curl buffering. The model counts
logical payload/metadata bytes, not Python object allocation or RSS. Neither
measurement claims a hard bound for the complete native process.

Coverage is one loopback HTTP/1.1 body transfer at a time, binary/empty/small
bodies, pause, resume, closed delivery suppression, cancel, generations, and
bounded modeled admission. TLS, DNS, compressed bodies, HTTP/2 and HTTP/3,
multiplexing, multiple pause reasons, OOM, multithreaded calls, fairness,
uncooperative hosts, deadline accuracy, and production shutdown remain untested.
Sanitizers instrument the harness, not the installed libcurl binary. Finite
passing schedules cannot prove safety for all schedules or other adapters.
Root-level results and the RFC own the interpretation of final measurements.

[observed] Official libcurl documentation verified on 2026-10-20 states that
pause accepts none of a chunk and redelivers it; unpause may enter the write
callback synchronously and must stay on the handle's thread. Curl may retain
internal data while paused, especially with compression and multiplexing.
[curl_easy_pause](https://curl.se/libcurl/c/curl_easy_pause.html).

[observed] Callback sizes may vary, and accepted byte count controls success;
this is why the oracle compares complete bytes rather than callback boundaries.
[CURLOPT_WRITEFUNCTION](https://curl.se/libcurl/c/CURLOPT_WRITEFUNCTION.html).
Removing an active easy handle halts its transfer and must occur outside curl
callbacks. [curl_multi_remove_handle](https://curl.se/libcurl/c/curl_multi_remove_handle.html).
Cleanup requires prior removal; some protocols can invoke progress/header
callbacks during cleanup, so backing remains valid until it returns.
[curl_easy_cleanup](https://curl.se/libcurl/c/curl_easy_cleanup.html).
