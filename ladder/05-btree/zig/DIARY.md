step: read REQUEST.md, SPEC.md, and sampled public fixtures (16-input-rules, 14-images, 11-cursors) plus bench op mix
step: tried `zig init` in kvstore/; it hung, so killed it and copied the template from lib/zig/init instead
friction: tooling: `zig init` blocked with no output for over 2 minutes and had to be killed
step: read lib/zig/init/src/main.zig and std/process.zig for the 0.17 entry point (`main(init: std.process.Init)`, init.io, init.minimal.args)
friction: lookup: needed std source to find 0.17 file reading (`std.Io.Dir.cwd().readFileAlloc(io, path, gpa, .unlimited)`) and stdout (`Io.File.Writer.init(.stdout(), io, &buf)`)
friction: prior-clash: expected `std.fs.cwd()` / `std.io.getStdOut()` from older Zig; 0.17 moved these under std.Io and they all take an explicit `io`
step: designed the store: node pool with free list, value text "NAME QTY TAGS" kept verbatim in size-classed slabs, cursors as (epoch, last key) in a hash map keyed by the packed name
step: wrote kvstore/build.zig (exe + test module) and src/main.zig (B-tree, parser, image codec, cursors, unit tests + fixture replay test)
friction: tooling: first `zig build test` spent roughly 10 minutes at 100% CPU compiling the build runner on a cold cache, with no progress output
friction: lookup: `b.pathFromRoot` no longer exists in the 0.17 std.Build; got the fixture dir to tests with `options.addOptionPathUntracked("fixtures_dir", b.path("../fixtures/public"))`
step: `zig build test` passes (field parsing, basics, save/load round trip, 20k randomized ops with check, all public fixtures)
step: built with `zig build -Doptimize=ReleaseFast`; tools/check.sh shows 16/16 fixtures and an identical benchmark on the first full run
friction: tooling: my `pgrep -f "zig build test"` wait loop matched its own shell command line and never exited; had to stop it by hand
step: hand-checked edge cases (max u64 key with a strict cursor next, end repeating, invalidation checked before end, bad hex, empty image, KV_INPUT fallback)
step: measured 5 runs of /usr/bin/time -l on bench: user 0.08-0.10 s, sys 0.00 s, max RSS 10551296 bytes each run
final: fixtures=16/16 bench=identical cpu_ms=90 rss_mb=10.1
