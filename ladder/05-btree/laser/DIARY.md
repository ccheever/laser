# DIARY

step: read REQUEST.md, SPEC.md, docs/laser-guide.md, std/prelude.lsr and the examples; surveyed fixtures and the bench op mix (put/get/del/scan only, no cursors or images).
step: probed env/fs/console/native build in a scratch package outside this directory.
friction[lookup]: how to open a file by path — prelude only has `caps.fs.read_dir(dir).read(name)`; had to discover by experiment that `read_dir` wants an absolute directory (`"."` and `""` give FsError.Escapes/NotFound), so a relative KV_INPUT must be joined with `$PWD`.
friction[language]: there is no argv capability in `Caps`, so the spec's "first command-line argument" form cannot be implemented; only KV_INPUT is read.
friction[prior-clash]: expected `console.print` to append a newline like println; it writes the string verbatim.
friction[tooling]: native C emitter rejects interpolated strings (`` `lines ${n}` ``) with E_UNSUPPORTED "does not yet lower this expression"; used `.concat` instead.
friction[tooling]: native C emitter rejects `bytes.slice` ("does not yet lower the library function bytes.slice"); decoded the whole script once with `string.from_utf8` and cut fields with `string.slice`, falling back to `bytes.from_list` of a pushed `List<u8>` when the script is not UTF-8.
step: confirmed in a probe that value types holding Lists, `inout` params, `xs[i] = v`, recursion, u64 arithmetic, `i64.try_from`, `u8.try_from`, `string.split` all build natively.
step: wrote kvstore/ (btree.lsr flat-array B-tree t=4, format.lsr parsing/printing, image.lsr save/load, main.lsr dispatch and cursors); `laser check` clean on first try.
step: native build passed 16/16 public fixtures on the first run.
friction[tooling]: bench was quadratic (20k lines 0.28s, 500k never finished) because the C emitter `clone_buf`s a string field of an `inout` record (`sc.text`) on every pass to a read-only `string` parameter; found only via `sample` + reading main.c. Fixed by passing the script text as its own read-only parameter.
step: bench output identical; ~0.52s user, ~52MB RSS.
step: packed node key counts, leaf flags and keys into one stride-8 u64 array (children in a parallel List<size>) so a search step reads two cache lines instead of four.
friction[language]: `u64 as size` is accepted for a constant but refused (E_TYPE_MISMATCH "as may fail") for a runtime u64 even though size is 64-bit, so children could not share the u64 key array without a checked `size.try_from(..).unwrap()` per step; kept a separate `kids: List<size>`.
friction[tooling]: the generated C copies the 10 MB script several times: a `match` arm binding (`Some(d) => d`) clone_bufs its payload, `string.from_utf8(data)` clones a still-live argument, and passing a match-bound string to an `own` parameter while also lending its view clones it again. Found by reading main.c; moved the read into a temporary argument.
step: moving the line loop into `run_script` over a `string` view cut bench CPU from ~0.50s to ~0.15s (cause not pinned down in the C); RSS 49MB -> 39MB with the `own` text parameter.
step: tried a bytes-only script (no whole-file string): RSS 30MB but CPU 0.20s from per-field List<u8> -> bytes.from_list -> string.from_utf8 allocations; moving record names/tags into a byte arena to drop those allocations entirely.
friction[tooling]: bench timings swung 3x between runs (0.15s vs 0.50s for the same binary) because the host load average was ~70; my "0.15s" for the string-view version was noise. Switched to interleaved runs with medians (a small cmp script) before comparing variants.
step: record names/tags now live in one byte arena (offset + u8 name length + u16 tags length, tags stored right after the name, compaction when dead bytes exceed live ones); puts allocate no strings and the script is read as bytes only (no UTF-8 decode, so non-UTF-8 lines just fail validation). Interleaved median 0.13s vs 0.155s for the string version; RSS 28MB vs 40MB.
step: split the line loop into `run_chunk` (runs lines until N output bytes are pending) so `main` flushes through caps and tests drive scripts without caps.
step: wrote kvstore/tests.lsr (integer/name/tag/cursor field rules, basic ops, malformed and ignored lines, cursors incl. invalidation and the u64-max end, hand-computed image bytes plus load round trip, bad images, a 3000-op random insert/delete run checked against a Map model, a full drain back to one empty leaf); `bin/laser test kvstore` 10/10 under Pilot.
friction[prior-clash]: wrote `18446744073709551615` as a `size` limit expecting size to be a 64-bit usize; the checker says the literal is outside size (so size is narrower than u64, which also explains the `u64 as size` refusal).
friction[tooling]: `laser test --target native` cannot build this package: host capabilities in `main` ("fakes remain unsupported") and `Map` in a test are E_UNSUPPORTED natively, so tests run under Pilot only.
friction[prior-clash]: `/usr/bin/time ... 2>&1 >/dev/null | awk` under zsh sent program output into the pipe too (MULTIOS), giving garbage cpu numbers; grouped the redirect as `{ ...; } 2> file`.
step: spec/golden check: no prose-vs-golden disagreement found; extra edge scripts (empty file, empty-image load invalidating a cursor, relative KV_INPUT joined with $PWD, non-UTF-8 name byte) behave per spec.
step: final verification: native build, 16/16 public fixtures byte-identical, bench output identical (cmp), 5 timed runs of /usr/bin/time -l (cpu 140,150,130,140,130 ms; rss 26.5,28.1,28.9,28.4,26.5 MB).
final: fixtures=16/16 bench=identical cpu_ms=140 rss_mb=28.1
