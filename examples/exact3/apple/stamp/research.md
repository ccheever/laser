# Apple stamp port study

## Manifest impact

The pinned schema fits a u16 byte-offset index. K keeps one byte of impact and the original key at each offset, probes by binary search and exports the ordered constants for the Rust interface. Base snapshot 005 supplies byte comparison. No per-lookup heap or persistent state is needed. The consumer still owns its serde types. The directory and layout graph examples informed the ownership split. No code from them was needed.

The first replay used the unmodified manifest module and its build script in isolation while Cargo compiled the full graph. All 372 comparisons passed. A zero-return mutation failed 22 tests. An initial mutation sweep found missing short-buffer checks in the tests and one equivalent branch. Added exact-fit, one-short, unknown-scope and out-of-range probes. The initial nonadvancing search mutant required stopping its Node worker. The replay now runs under a VM timeout.

## Boundaries

Base 005 provides text comparison and UTF-8 validation, hexadecimal digits, SHA-256, JSON cursor and unquoting. The join selects transitively used declarations from unchanged copies, including kernel/schema, plan/kernel-helpers, plan/semantics and vector. The local field encoding is a byte tag, a little endian u32 length and a borrowed span. AstWriter counts the full byte requirement even on a short loan. Never publish short output. Local helpers cover XML escaping, dotted versions, Unix path components, sort with duplicate conflict detection, and split u128 masks. They are specific to this interface.

The plan driver supplies rows and calls the existing core-plan presentation and ancestry queries. Contract compilation, scene capability queries, image baking, core-link font stacks and plan-site vector lowering use the original dependencies. There is no replacement compiler or image codec here. A positive classification vector only compares the final predicate given the reason count. It does not prove the reasons. The Rust harness separately logs whole answers, callback order and receipts with temporary output roots normalized. The integration overlay leaves every unported body in place. Neither a green integration test nor the size of a vendored file measures replacement.

## Integration checkpoint

Serial Cargo integration passed 18 stamp tests, 3 icon tests and the dependent exact-apple-tool text_styles target (13 passed, 7 ignored upstream). The latter exercises uikit_style_refusals. An earlier parallel Apple Tool library trial was stopped after it spawned nested Cargo builds beyond the lane limit. It had already reported failures in canvas wrapper, image source stamp, and launch proxy tests. The default adapter test now uses one Rust test thread and offline subprocesses.

Privacy merges are ordered by repeated minimum selection over host and grant-implied fields. This trades quadratic scans of small sets for a single linear scratch loan. Empty output uses vendored toolchain/api. An early probe trapped on a five-byte grant compared against an eight-byte prefix. Added explicit length guards for all four prefixes. The join remains useful for private records shared by value and declaration selection across vendored sources. The record import update alone does not remove it.

## Updated dependencies

After the local merge at 9a723f226 the join also includes the vector lane's SVG parser, math, template lowering and record encoder and the native core-plan gesture dataset interpreter. Raw plan instructions are translated to the latter's pc, opcode, operand and auxiliary word stream. Core-plan still supplies presentation queries involving evaluated style rows. The original template tests call the vector crate directly for three malformed shapes. The oracle observes those calls too, then replays each error through K. The stamp adapter uses the real Exact3 plan-site vector baker as that dependency's K API starts at an already lowered tape. The overlay calls no Rust template lowerer.

All outputs are scratch-owned until success. A host byte loan is limited to u32::MAX on each ABI call. Malformed borrowed fields, insufficient caller buffers, non-UTF-8 and impossible wire lengths are tested independently of valid UTF-8 Rust strings. The Rust API can represent larger values on the native host. The adapter does not recover from allocation failure or traps.

## Evidence and misses

The last replay groups 1,021 predicates by Rust module. The 119 K tests include 28 handwritten private or misuse probes. They agree across optimized native, forced-check ASan/UBSan and Pilot. All 119 also pass in Wasm. The native and Wasm library checks each have 1,364 Lean-approved sites and 839 residual sites with runtime checks. This is safety evidence under entry assumptions. It does not establish semantic equivalence for unobserved inputs.

There are 21 original cases, 89 classification calls, 20 stamp attempts and four catalogue queries in 134 normalized trace records. The integrated harness compares the complete logged trace and all predicates with the original crate. Durations become presence bits, arbitrary temporary path prefixes become placeholders, and the trace retains callback phases, result or error codes and the product receipt after each attempt. The comparison omits wall time, complete OS error text and forced power loss. Core compilation, typed record construction and some of the failure handling are shared Rust in both runs. Only the implemented portions of a row receive differential credit.

The standard gate refuses one isolated mutation for each of 13 implementation files. Additional kmutate sweeps used `AST_ONLY=<module>` and `./check.sh fault` against the committed data. They sampled 40 changes per file except publication, which had 30 candidates. Development sweeps were repeated after probe changes. Initial survivors exposed missing invalid UTF-8, duplicate host IDs, exact-fit writes, key policy, style decisions, empty and implied privacy grants, nested schema roles and short frames. An extra eight seeds on each of gesture, lib, host_manifest and vectors after widening detected three more vector gaps. The new probe checks error status 31, malformed selected fields and empty catalogues. All three faults were separately refused on rerun. The six observationally equivalent cases are in mutation-survivors.tsv. The sampling does not exhaust all possible faults.

The Apple Tool library run on the intermediate adapter completed with 410 passes, 17 ignored and 2 failures. The same two tests failed on a clean copy of the original Rust workspace, with the same diagnostics. The wrapper passed --print to /usr/bin/env, which rejected the argument. The source-size ratchet measured 23,066 Swift lines against a 23,000 limit. See [failure output](oracle/dependent-failures.txt). The control excluded unrelated tests. The full library run predates the last host metadata and catalogue driver replacements. The final adapter gate runs every stamp test and the entire dependent text_styles target. It does not claim a clean dependent suite.

Remaining blockers are plan and manifest production, Rust serde and external value types, the plan-site drawing producer, native image and font-stack helpers, and host operations including file traversal, locks and the signing closure. Unported original bodies are still present in the scratch copy and portions of classification and validation remain handwritten Rust. The public interface and coverage table describe those boundaries. K currently handles the success and failure transitions between final assembly and signing. The earlier stage-model transitions are directly probed, while the Rust orchestration still issues them in production order.

## Baseline

The named workload is repeated manifest-impact lookup over every pinned key, a seeded edit of each, unknown spellings and the refusal fixtures. Both paths use optimized code and the same process harness. Each arm makes 645,000 calls per sample. A checksum is compared before accepting a pair. Seven raw pairs and whole-process peak RSS are in baseline.json. The shared host and the cost of crossing the ABI make this a baseline for this one lookup workload. It is not a bundle stamping benchmark.

The last run measured medians of 80.49 ms in Rust and 36.18 ms in K. All fourteen processes reported 16,676 KiB peak RSS and a checksum of 1,100,000. The timer covers the lookup loop. Shared-machine samples varied substantially. The process includes both linked implementations.
