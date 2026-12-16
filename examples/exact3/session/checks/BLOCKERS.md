# Session checks

## Friction

### Long documents

The public Body::parse takes &str. Its length can exceed a single u32
on native Rust, as can the seven-word rows and the canonical packet.
The pinned compiler rejects the direct wide offset in narrow.lsrk.

```text
pub fn narrow(s: Slice[u8], at: u64) -> u8:
	return s[at]
```

`laser check narrow.lsrk` reports

```text
[LSR0105] Error line 2:2 (45..57): storage index or extent: expected `u32`, found `u64`
```

I used checked u32 windows and u64 size calculations. A segmented tape,
packet and tokenizer with carry for escapes and numbers would be needed
for unlimited native input. A wide index alone would not solve Wasm.
The adapter still cannot project such a document.

### Retained arenas

Table.hits and Table.errors must survive independent calls from a mutex
shared between threads. In log.lsrk the attempted form was

```text
@export_abi
pub fn append(edit hits: Arena[u64], id: u64) -> bool:
	return hits.push(id)
```

`laser build log.lsrk --release --lean --emit-abi . --static-lib liblog.a`
reported `log.append  no ensures requested` and no diagnostic, with no
callable append in log.rs. I wanted a generated, movable, exclusively
borrowed owner for the combined portable library. I used K-owned log
positions and caller-lent storage at the adapter. The typed engine
objects stay in the host for the existing driver.

### Joined Wasm replay

The lead uses a custom 1 MiB stack to run all groups' tests. The
following small consumer for Table.hits imports unchanged shared files.

```text
from "types.lsrk" import SesHit
from "hits.lsrk" import ses_hit_append

pub fn test_ses_repro() -> bool:
	var log: Arena[SesHit]=arena_new(0)
	return ses_hit_append(edit hits: log,event: 1,work: 2,reply: 3)
```

`laser build imported.lsrk --lean --release --target=wasm32 --wasm-ld-arg -zstack-size=1048576 -o imported.wasm` returned

```text
error: Wasm arena loans between modules exclude custom shims and linker arguments
```

I wanted checked arena imports with the lead's stack size. Keep the
imports for standalone builds. In the joined graph, include both short
shared function bodies once next to their callers, preserving shared
record identity and the existing stack setting.

## Joined library

The full 16-group graph at aa4e82d684 stops at origin/policy.lsrk:44.
The transport function acquired an editable scan and three flags. The
caller still supplies two arguments. The compiler reports

```text
$BUILD/session.lsrk: K line 14717: ses_under_root mutates scan. Use `edit scan:` at the call
```

See oracle/joins.json. Only the lead and those groups may change that
interface. The eight groups through editing build on both targets.
