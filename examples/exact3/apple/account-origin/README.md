# Apple account origin

Experimental port. The table defines the target interface. See
[coverage.csv](coverage.csv) for implemented scope. K names omit the
`ao_` prefix. The crate root groups these entries, with origin C
entries restricted to Apple. The ABI passes text as borrowed UTF-8 and
uses u32 offsets, u64 counts and explicit presence tags.

| Rust public item | K operation or boundary | State owner |
|---|---|---|
| wait_ns, AccountOrigin::wait_ns | wait | K selects idle or elapsed nanoseconds from host clock samples |
| Request { id, method, url, headers, body }, Debug | issue, token, host debug | K numbers work, host carries owned payloads and redacts values |
| Answer::Response { status, headers, body }, Failed { kind, message } | response, token_result | K selects completion, host transfers buffers |
| TOKEN_WAIT, SheetDone, SendDone | timeout, gate, inbox | K controls cancellation and debt, host retains callbacks until consumed |
| Carrier::{authorize,send,cancel} | dispatch requests, gate | host performs sheet and HTTP operations under gate |
| encode_headers, decode_headers | encode, decode | K frames bytes and publishes validated spans in order |
| SESSION, SILENT, RECORD | session, silent, field | K launch policy and field order |
| read_record, write_record | record, grants, write | K owns offsets, error order, splitting and grant selection. OAuth validates configuration |
| Launch { config, product, directories }, Launch::native, Measure | launch, host measure and entropy | K selects product options. Host lends platform, plan and directory objects |
| Startup::{Active,Prewarming}, Prepared { envelope,backend,auth }, Launcher | start, install | K gates launch, host carries backend and one-shot closure |
| AccountOrigin::{new,begin,starting,prepared,refused,activate,active} | start, install, activate, open | one origin frame controls consumption of the launch |
| AccountOrigin::{protected_data_available,pump} | unlock, loaded, pump, follow | K orders startup, retry and door requests. Host executes workers and door calls |
| AccountOrigin::{mount,engine_for,engine,snapshot,phase,generation,partition,store} | follow, engine, door projections | K assigns nonzero mounts. Door owns engine data, store outlives door |
| AccountOrigin::{settled,outstanding,deadline,stale,cancelled}, Drop | settled, inbox, wait, retire, cancel | K accounts debt and orders retirement. Host retains opaque tickets |
| AccountOrigin::{failure,begin_failure,refusal} | failure, door projections | origin retains launch error, door retains refusal |
| Answers { refused, reads }, prime | lease, read, wrote | K controls recording. Host holds typed lease and answer values |
| Trying::{new,primed,inner,prime,trying}, TypedBackend, LeasedBackend | scope, lease, read, wrote | K chooses serve, record or through, host executes synchronized backend calls |
| SERVICE, ExactAccountHost | service, host ABI | host retains Swift context through final wake and releases it once |
| exact_account_origin_{begin,pump,mount,view,refused,protected_data,deadline_ns,body_ceiling,free} | host ABI over origin operations | host owns pointers, file read, Keychain and callback lifetimes |
| exact_account_origin_{authorized,answered} | sheet, response | K classifies completions before host consumes each callback |
| AccountOrigin::view, exact_account_view_{open,free,error} | engine, view ABI | view borrows one mount and holds last error and returned text |
| exact_account_view_{live_clock,deadline,wake} | base, due, leeway, wake | K translates time, host lends clock |
| exact_account_view_{resize,run,take,take_haptics,identifiers,acknowledge,refuse} | verdict, view ABI | K judges results, engine owns revisions and callbacks |
| exact_account_view_{scrolled,press,text,field_edit_queued,scroll_quiet,scroll_interactive,take_renewed} | verdict, view ABI | engine takes input for displayed target. Last two are inert |

## Measurement plan

Measure the public wait function on mixed settled, missing, due and
future deadlines. Compare the same prebuilt Instant pairs in optimized
Rust and across the K ABI with a Rust repeat control. Alternate order,
record nanoseconds per batch, paired ratios and peak process RSS. Require
the entire paired 95% interval below 1 and integrated evidence before
considering adoption. Keep shipping Rust for all unresolved costs.

## Reproduce

Set RUST_TREE to the pinned Exact3 workspace, with LASER, LASER_LEAN_CHECK,
K_PIN, EXACT3_PIN, RUSTUP_TOOLCHAIN, LASER_CACHE_DIR and CARGO_TARGET_DIR
from the port environment. Run `./check.sh` to compare the committed vectors,
`./check.sh replay` for K alone, or `./check.sh bench` for the wait workload.
The benchmark prints Rust, K and Rust repeat per line in nanoseconds for
512,000 calls. It discards three warmups and checks return checksums.
