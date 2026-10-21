# Reentrant revision publication through real libcurl

[confirmed] ccheever requested this follow-up in [the fixed plan](../FOLLOWUP-PLAN.md).
[inferred] This native surrogate asks whether explicit publication fencing can
compose with a synchronous value-returning foreign callback under one stated
serialization assumption. It does not execute Laser or establish checker behavior.

Run on the assigned Hetzner host with Python 3 and libcurl development files:

```sh
python3 reentrant_publication/run.py --output /absolute/new/evidence.json
```

The runner refuses an existing output, builds one C++ child at a time in ignored
`build/`, uses `curl-config` flags, and always enables ASan/UBSan with fatal
recovery. `CXX=clang++-18` can select the compiler. It records source hashes,
compiler/curl versions, commands, PIDs, exits, full compact child stdout/stderr,
watchdog kills/reaping, and loopback server shutdown/join. An error is preserved
in the new JSON and returns nonzero. It returns zero only when `candidate_pass`
and `all_controls_detected` are both true and cleanup completed.

[observed] The source binds an independent Python HTTP server to numeric IPv4
loopback on an ephemeral port. The Python-owned deterministic binary payload is
521 bytes, including every byte value, NUL, and a non-ASCII suffix. C++ gets the
URL, mode, schedule, and output filename, never the expected fixture or digest.
Proxies and redirects are disabled; the native URL parser permits only numeric
loopback plus `/fixture`. This is an explicitly authorized local host integration
experiment, separate from the ordinary repository gate.

The first real write callback returns `CURL_WRITEFUNC_PAUSE` without accepting
bytes. After the pause is observed, the probe invokes
`curl_easy_pause(CURLPAUSE_CONT)`. On libcurl's replay the application hook enters,
mutates state, and returns its actual byte-count decision while that foreign call
is still on the stack. Its return is passed through to libcurl. The adapter is a
one-shot application hook on the first replay; further transport chunks only fill
operation-owned backing. Packet/chunk sizes and elapsed time never select the
schedule. Operation backing and callback userdata stay live through host cleanup,
including when the already-running hook closes the application registration.

The operation captured value 7, revision 41, and registration generation 101.
The pending result is value 70, tagged with revision 41 and generation 101.
Candidate schedules are:

| Schedule | Callback or pending action | Required publication |
|---|---|---|
| unchanged | no state change | install 70 at revision 41/generation 101 |
| edit | value 9, revision 42 | refuse |
| edit_undo | value 9 then 7, revision 43 | refuse despite equal final value |
| close | close the registration without changing revision | refuse |
| close_reopen | close/reuse same slot; preserve value/revision, generation 102 | refuse |
| stale_pending | edit while completion paused, before foreign entry | refuse |
| callback_refuse | actual application callback returns 0 | no bytes accepted; synchronous unpause WRITE_ERROR; refuse |

[inferred] The candidate's final revision/open/generation validation and install
form one callback-free section on the same native thread: no foreign call, yield,
or callback occurs between them. This is the complete serialization assumption.
No conclusion about arbitrary concurrent writers or cross-process installation
follows. Reopen gives a new registration its own revision namespace; holding all
other fields equal isolates why the registration generation is needed.

Five deliberately broken adapters have designated counterexamples:

| Control | Schedule | Required observed violation |
|---|---|---|
| check_before_only | edit | revision fence |
| value_only | edit_undo | revision fence despite value equality |
| missing_close | close | closed registration fence |
| missing_generation | close_reopen | reused registration fence |
| queue_value_callback | callback_refuse | synchronous return, decision-to-host correspondence, exact payload, synchronous host refusal |

The queued control copies callback bytes, invents `n` as the return to curl, then
runs the actual value callback after the foreign call returns. That callback
returns zero. Thus its eventual refusal cannot retroactively undo curl's byte
acceptance or success. Detection requires exactly the designated semantic
violations, successful execution, and no stderr. Crashes, timeouts, sanitizer
diagnostics, or unrelated transport errors never count as control detection.

[observed] The first remote run with libcurl 8.5.0 returned 23
(`CURLE_WRITE_ERROR`) directly from unpause after the real callback returned zero,
accepted zero bytes, and later emitted `CURLMSG_DONE` with result 0. The original
oracle incorrectly required that later message to repeat 23; this instrument
error is preserved in [the first evidence](../raw/reentrant-publication-1000-1/observations.json).
The revised `ordered-reentrant-publication-v2` relation requires actual
**synchronous unpause result 23**, zero bytes, no publication, and host-visible
error 23. It records the later completion code separately, permitting only
0 or 23 for retirement after that exact refusal; another error still fails.
The native `host_visible_error` preserves the immediate error ahead of the later
completion, and Python independently recomputes it and checks both raw event
projections. A later completion success cannot erase a host API error.

[observed] In official curl 8.5.0 source,
[`chop_write` and `Curl_client_unpause`](https://github.com/curl/curl/blob/curl-8_5_0/lib/sendf.c#L300-L419)
return the short-write error through local return values, and
[`curl_easy_pause`](https://github.com/curl/curl/blob/curl-8_5_0/lib/easy.c#L1015-L1019)
immediately returns that error; this path does not assign a multi completion
result. The version's [write-callback documentation](https://github.com/curl/curl/blob/curl-8_5_0/docs/libcurl/opts/CURLOPT_WRITEFUNCTION.3#L54-L63)
states that the libcurl function used returns `CURLE_WRITE_ERROR`, and its
[pause documentation](https://github.com/curl/curl/blob/curl-8_5_0/docs/libcurl/curl_easy_pause.3#L114-L117)
defines a nonzero direct return as an error after setting pause state.
[inferred] Treating immediate API status and later retirement status as distinct
is necessary here. The later 0 is an observed host detail, not a promise that all
curl versions or all callback failures have that completion behavior.

[observed] `run.py` independently reconstructs state from named mutations, checks
every public snapshot and accepted offset, callback nesting and entry/return
ordering, real pause return, actual decision counts and host outcomes, and exact
accepted bytes against its fixture. It requires successful fresh publication to
reject an always-refuse candidate. The native child supplies no pass verdict.
`commands[].stdout` contains the full ordered native JSON once; cases point to
their recorded PID and contain compact oracle results and public final state.

[inferred] Limits: this tests one libcurl boundary and bounded single-thread
schedules. It neither proves all host callback contracts nor memory release
budgets, Laser safety, scheduler fairness, or application repair effort. Wall time
is descriptive and watchdog-only. Allocation accounting is not part of this
experiment's public-state observation relation.

Related draft contracts: [callback lifecycle](../../../llp/0001.002-fire-language.spec.md#11-async-tasks-and-cancellation),
[ordered observations](../../../llp/0001.003-fire-toolchain.spec.md#32-the-trace),
and [foreign callback assumptions](../../../llp/0001.004-fire-targets-interop-and-migration.spec.md#5-foreign-functions-and-the-c-abi).
