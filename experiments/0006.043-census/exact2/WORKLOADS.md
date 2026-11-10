# exact2 CPU workload census

[observed] Product commit: **c789d844475fdefb1223ad495f445928167cf934**.
The private clone was made with `git clone --local /Users/ccheever/projects/exact2 /Users/ccheever/projects/laser-lanes/_src/exact2`.
No tracked product source changed. Added files are throwaway drivers, generated inputs and captures.
All commands below run in that private clone unless stated otherwise. No remote product operation was run.

[observed] Studio A reports `Mac17,15`, 36 logical CPUs, 274877906944 bytes RAM,
macOS 27.0.1 (26A434), Rust 1.97.0, Bun 1.4.2 and samply 0.13.1.
The lane limited Cargo to eight jobs and ran each benchmark on one application thread.
`profiles/*.load.txt` records `uptime` immediately before every capture.

## Context and selection

[observed] Read Laser's rules, scope fence, LLP 0000, empty foundation/current index,
LLP 0006.043 Summary/§3.3/§3.8/D2 and LLP 0010 phase-0 context with `llp-orient`.
Read the private product's AGENTS, rules, root LLP and benchmark READMEs.
Only census artifacts are changed here; Draft designs do not impose a new implementation gate.

[inferred] The first five workloads sample different existing application paths before selecting loops:
the product's real Caltrain lifecycle, its row-scaling benchmark, its flow-layout benchmark,
and the actual Markdown reader parser on two existing benchmark documents.
The sixth uses the existing Canvas gallery to cover CPU scene encoding.
These are component/end-to-end CPU runs, not estimates of a person's session-time mixture.

| ID | Existing input and size | Work performed per repeated invocation | Observed repetitions |
|---|---|---|---:|
| caltrain | `apps/caltrain/app.contract` (26,086 B), imported product components and `caltrain-data`; plan 54,082 B, baked plan 59,441 B; boot 281 nodes / 146 text nodes | Unmodified `metrics.rs` main: 20 compiles, 5 bakes, 20 decodes, 10 boots, 10 first layouts at 390×844; navigation, inheritance, ticks, five web boots and web update/batch serialization | 170 in 25.082 s |
| scaling | Inline Contract in `apps/caltrain/web/src/bin/metrics.rs:451`; 300, 3,000 and 10,000 distinct numeric rows | `scaling()`: bump, reversal and topology removal/recreation; 44 updates per size/action, runner layout at 390×844 and web-host dispatch/batch on each update | 4 in 25.552 s |
| flow | `FLOW_PROSE` (374 ASCII chars / B, 70 words), `metrics.rs:1052`, 8/32 paragraphs plus 8/32 rectangular exclusions; 400 px paragraph width, 800×2000 offer | `flow_metrics(22)`: cold, cached still, moved and plain still cases, including serial settlement; still phases do 100 layouts per sample; product assertions remain enabled | 61 in 25.246 s |
| markdown-corpus | `census-docs/corpus.md`, **2,556,440 B**, 38,936 lines | Actual `markdown_parse::parse` used by Markdown/LLP readers; link callback copies its target; parsed document is consumed and dropped each time; 6,840 output blocks | 2,174 in 25.004 s |
| markdown-dense | `census-docs/dense-inline-1m.md`, **1,049,237 B**, 2,529 lines | Same parser, dense emphasis/code/link syntax, 1,265 output blocks | 2,729 in 25.001 s |
| canvas | Eleven gallery geometry cells at 150×100 logical / 300×200 backing pixels, **20,480 B**, 733 records total | Production `list::records` validation and `Replayer::apply` into Vello scenes; reuse canvas state, reset frame scenes; no GPU/device creation or submission | 1,088,820 gallery sets in 25.000 s |

[observed] Caltrain/scaling/flow come from `scripts/metrics.mjs`'s native metrics target,
whose own comments distinguish runner/kernel work from browser/phone frames.
Markdown inputs come byte-for-byte from `bench/markdown/docs.mjs`:
`corpus.md` concatenates the 40 largest LLPs at historical commit `9dbaded0`;
`dense-inline-1m.md` is that benchmark's seeded generator, not a new kernel microbenchmark.
`input-identity.json` records document, canvas-list and measured executable SHA-256 hashes.
The corpus median line is 72 B (maximum 3,246); dense inline is 14 B (maximum 1,211).

[observed] The gallery cells are `arc,caps,dash,arcto,roundrect,linear,radial,alpha,composite,clip,clear`
from `apps/canvas-gallery/fixtures.ts`, recorded by the production JS `Recorder`.
They include paths, dashes, gradients, alpha, clips, and 21 composition operators.
No text/image callbacks were requested; the driver panics if one is requested.

## Reproduce inputs and builds

[observed] The commands used, with destination variables expanded in the captures:

```sh
SRC=/Users/ccheever/projects/laser-lanes/_src/exact2
ART=/Users/ccheever/projects/laser-lanes/d2-exact/experiments/0006.043-census/exact2
cd "$SRC"
python3 "$ART/prepare-drivers.py"
mkdir -p census-canvas canvas/vello/examples
cp "$ART/canvas-inputs.ts" census-canvas/generate.ts
cp "$ART/canvas-driver.rs" canvas/vello/examples/census_canvas.rs
/Users/ccheever/.bun/bin/bun census-canvas/generate.ts
node --input-type=module -e "import {writeDocs} from './bench/markdown/docs.mjs'; writeDocs(process.cwd(), process.cwd()+'/census-docs');"
export CARGO_TARGET_DIR=/Users/ccheever/projects/laser-lanes/_src/exact2-target
export CARGO_BUILD_JOBS=8 CARGO_PROFILE_RELEASE_DEBUG=2 CARGO_PROFILE_RELEASE_STRIP=false
export BUN=/Users/ccheever/.bun/bin/bun
cargo build --release --locked -p markdown-parse --example census -p caltrain-web --bin census_metrics --bin metrics
cargo build --release --locked -p exact-canvas-vello --example census_canvas
```

[observed] `prepare-drivers.py` copies the pinned `metrics.rs`, renames only its `main`,
and appends a 25-second repetition wrapper. It also writes the small Markdown parse driver.
The original per-phase clocks, outputs, validation and diagnostic allocator are retained.
The canvas example has its own name so it cannot overwrite the Markdown executable.
The first build failed because the bake did not find `bun` on its child PATH;
setting `BUN` to the existing 1.4.2 executable resolved it (`profiles/build.log`).
Final builds passed (`driver-build.log`, `canvas-build.log`). No dependency installation was needed.

## Capture commands

[observed] For every row, first run `uptime > "$ART/profiles/<ID>.load.txt"`, then:

```sh
samply record --save-only --unstable-presymbolicate --rate 1000 -o census-caltrain.json.gz "$CARGO_TARGET_DIR/release/census_metrics"
samply record --save-only --unstable-presymbolicate --rate 1000 -o census-scaling.json.gz "$CARGO_TARGET_DIR/release/census_metrics" --scaling
samply record --save-only --unstable-presymbolicate --rate 1000 -o census-flow.json.gz "$CARGO_TARGET_DIR/release/census_metrics" --flow
samply record --save-only --unstable-presymbolicate --rate 1000 -o census-corpus.json.gz "$CARGO_TARGET_DIR/release/examples/census" census-docs/corpus.md
samply record --save-only --unstable-presymbolicate --rate 1000 -o census-dense.json.gz "$CARGO_TARGET_DIR/release/examples/census" census-docs/dense-inline-1m.md
samply record --save-only --unstable-presymbolicate --rate 1000 -o census-canvas.json.gz "$CARGO_TARGET_DIR/release/examples/census_canvas"
```

[observed] stdout/stderr are in `profiles/<ID>.run.log`. Raw gzip captures are retained
as `profiles/<ID>.json.gz`; every individual raw capture is below 1 MB.
Uncompressed raw profiles, dSYMs and samply sidecars stay in the private clone/target.
To regenerate exact inline symbolication after building the same binaries:

```sh
xcrun dsymutil -j 2 "$CARGO_TARGET_DIR/release/examples/census" -o "$CARGO_TARGET_DIR/release/examples/census.dSYM"
xcrun dsymutil -j 2 "$CARGO_TARGET_DIR/release/census_metrics" -o "$CARGO_TARGET_DIR/release/census_metrics.dSYM"
xcrun dsymutil -j 2 "$CARGO_TARGET_DIR/release/examples/census_canvas" -o "$CARGO_TARGET_DIR/release/examples/census_canvas.dSYM"
python3 "$ART/summarize.py"
python3 "$ART/select-loops.py"
```

[observed] `summarize.py` uses `atos --offset -fullPath -inlineFrames` and `rustfilt`.
The retained `profiles/<ID>.frames.json.gz` stores exact-PC source/inline results and
permits reanalysis without rebuilding. The unstable samply sidecar supplied symbol names
for system libraries; its function-start line numbers were not used to choose loops.

## Limits and omitted runs

[observed] `bench/list`, `heavy-list`, `crypto-list`, `extra-heavy` and `board` describe
signed device runs or graphical host runs; the lane did not drive shared devices,
install/sign apps, acquire the shared screen, or invoke scripts with SSH build paths.
`bench/markdown/run.mjs` requires Accessibility/Screen Recording and presents scroll frames.
Instead, this census uses its identical document inputs on the reader's real parser.
The Canvas run reaches CPU scene encoding only; CPU WGPU submission/driver time,
CoreText/Parley shaping, image decoding, browser DOM, live I/O and GPU execution are unmeasured.
The layout metrics use the product's monospace measurer, not a font stack.

[inferred] A shipping UI session could weight these paths very differently.
The Markdown captures overlapped the tail of this lane's build (eight-job maximum);
load was 22.00 at corpus start and declined to 2.95 by Canvas.
The scaling/flow captures overlap by about 0.6 s at their boundary (raw profile meta.startTime and shutdown times). CPU shares, not comparative
throughput claims, are the result. Each workload has one capture, so no confidence interval
or product-wide frequency weighting is claimed. No speedup or derivation was attempted.
