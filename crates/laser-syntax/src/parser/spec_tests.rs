//! Verbatim fenced examples from LLP 0001.002, with explicit wrappers for
//! statement-only examples. Editorial ellipses are tested as syntax errors.

use super::syntax_tests::roundtrip;
use super::*;

const SECTION_4_2: &str = r####"type Account = { id: AccountId, owner: string, balance: i64, closed_at: Option<Timestamp> }   // portable: an object
value type Key = { bytes: List<u8> }                                                          // unique, moved, structural ==
frozen type Row = { id: string, fields: Map<string, Value> }                                  // immutable, shared, structural ==
type AccountId = u64 as newtype
enum Link { Online, Offline, SignedOut, Ended { reason: Refusal } }
type Pair = (string, i53)
type Window = [16]u8            // fixed array, inline storage
"####;

#[test]
fn section_4_2() {
    roundtrip(SECTION_4_2);
}

const SECTION_4_5: &str = r####"pub fn encode(values: []Value) -> List<u8> ! {alloc, trap}
pub fn load(fs: Fs, r: Region, path: OsPath) -> Result<Config @r, LoadError> ! {io, alloc}
pub async fn fetch(net: Net, url: Url) -> Result<Response, NetError> ! {io, alloc, async}
let add_tax = |x: i53| x + x / 10
"####;

#[test]
fn section_4_5() {
    let (items, statement) = SECTION_4_5.split_at(SECTION_4_5.find("let add_tax").unwrap());
    roundtrip(items);
    roundtrip(&format!("fn example() {{\n{statement}}}\n"));
}

const SECTION_4_6: &str = r####"pub trait Codec {
  fn encode(self, inout out: List<u8>) ! {alloc, trap}
  fn decode(bytes: []u8) -> Result<Self, DecodeError> ! {alloc}
}
impl Codec for Message { ... }
pub fn roundtrip<T: Codec + Eq>(x: T) -> bool ! {alloc, trap} todo
"####;

#[test]
fn section_4_6() {
    let mut diags = Diagnostics::new();
    let (file, _) = parse_file(FileId(0), SECTION_4_6, 0, &mut diags);
    assert_eq!(diags.error_count(), 1, "{diags:?}");
    assert_eq!(diags.items[0].code, "E_UNEXPECTED_TOKEN");
    assert_eq!(
        &SECTION_4_6[diags.items[0].span.start as usize..][..3],
        "..."
    );
    assert_eq!(file.items.len(), 2);
    roundtrip(&crate::print_file(&file));
    // Empty bodies exercise the intended grammar without accepting editorial ellipses.
    roundtrip(&SECTION_4_6.replace("...", ""));
}

const SECTION_8_4: &str = r####"region scratch {
  let msg = json.decode<Message>(scratch, buf)?        // msg: Message @scratch
  let rows = promote(msg.rows)                         // rows: List<Row>, owned, allocation visible
  state.rows = Frozen.new(rows)                        // owned -> managed, explicit
}                                                      // scratch freed; msg invalid and unreachable
"####;

#[test]
fn section_8_4() {
    roundtrip(&format!("fn example() {{\n{}}}\n", SECTION_8_4));
}

const SECTION_8_8: &str = r####"pub resource Subscription { fn close(own self) ! {io} }
using sub = client.watch(query, on_change)?            // closed at block end, or on `sub.close()`
let h: Handle<Subscription> = sub.handle()             // storable in objects; valid until the owner closes
"####;

#[test]
fn section_8_8() {
    let (items, statements) = SECTION_8_8.split_at(SECTION_8_8.find("using sub").unwrap());
    roundtrip(items);
    roundtrip(&format!("fn example() {{\n{statements}}}\n"));
}

const SECTION_9_2: &str = r####"pub async fn main(caps: Caps) -> Result<(), SyncError> ! {io, async} {
  provide caps.net as net, caps.clock as clock {
    await sync_all()                                  // takes net and clock from the enclosing provide
  }
}
pub async fn sync_all() -> Result<(), SyncError> ! {io, async} uses net, clock { ... }
"####;

#[test]
fn section_9_2() {
    let mut diags = Diagnostics::new();
    let (file, _) = parse_file(FileId(0), SECTION_9_2, 0, &mut diags);
    assert_eq!(diags.error_count(), 1, "{diags:?}");
    assert_eq!(diags.items[0].code, "E_UNEXPECTED_TOKEN");
    assert_eq!(
        &SECTION_9_2[diags.items[0].span.start as usize..][..3],
        "..."
    );
    assert_eq!(file.items.len(), 1);
    roundtrip(&crate::print_file(&file));
    // Empty bodies exercise the intended grammar without accepting editorial ellipses.
    roundtrip(&SECTION_9_2.replace("...", ""));
}

const SECTION_11: &str = r####"pub object type Listener = { on_change: fn(Frozen<List<Row>>) ! {io} }

pub async fn main(caps: Caps) -> Result<(), Refusal> ! {io, alloc, async, trap} {
  using scope = Scope.new()
  let client = create_client(scope.handle(), caps.net, caps.clock)
  using sub = observe(client, Query.all(), Listener.new())?
  await scope.run_until_cancelled()
}
"####;

#[test]
fn section_11() {
    roundtrip(SECTION_11);
}

const SECTION_12: &str = r####"test "key order is byte order" {
  let a = encode([Value.Int(-1)]), b = encode([Value.Int(0)])
  assert a < b
}
"####;

#[test]
fn section_12() {
    roundtrip(SECTION_12);
}

const SECTION_17_1: &str = r####"pub object type Watch = { query: Query, generation: i53, listeners: List<Listener> }
pub object type ClientState = { link: Link, watches: Map<string, Watch>, pending: List<PendingWrite> }
pub object type Client = { state: ClientState, scope: Handle<Scope>, net: Net, clock: Clock }

pub fn create_client(scope: Handle<Scope>, net: Net, clock: Clock) -> Client ! {alloc, trap} {
  let state = ClientState { link: Link.Online, watches: Map.empty(), pending: List.empty() }
  Client { state, scope, net, clock }
}

pub fn observe(client: Client, own q: Query, on: Listener) -> Result<Subscription, Refusal> ! {io, alloc, trap} todo
"####;

#[test]
fn section_17_1() {
    roundtrip(SECTION_17_1);
}

const SECTION_17_2: &str = r####"#[profile(systems)]
pub fn encode(values: []Value, inout out: List<u8>) ! {alloc, trap} {
  for v in values {
    match v {
      Value.Null => out.push(0x00),
      Value.Bool(b) => {
        out.push(0x01)
        out.push(if b { 1 } else { 0 })
      },
      Value.Int(i) => {
        out.push(0x02)
        out.extend(order_preserving_i64(i))
      },
      Value.String(s) => {
        out.push(0x03)
        escape_terminated(s.bytes(), out)
      },
      _ => encode_rest(v, out),
    }
  }
}
pub fn decode(bytes: []u8) -> Option<List<Value>> ! {alloc, trap} todo
"####;

#[test]
fn section_17_2() {
    roundtrip(SECTION_17_2);
}

const SECTION_17_3: &str = r####"pub const APP_ID = "com.exact.realworld"
pub const GRANTS = "net.fetch https://api.realworld.show\nsecret.keep realworld.jwt"
#[derive(Schema)] pub type Article = { slug: string, title: string, favorited: bool, favorites_count: size }

pub async fn answer(source: string, args: []Value, store: Store) -> Result<Value, DataError> ! {io, alloc, async} uses net {
  match source {
    "article" => Ok(json.to_value(await article(args[0].as_string()?, store)?)),
    _ => Err(DataError.UnknownSource { source }),
  }
}
"####;

#[test]
fn section_17_3() {
    roundtrip(SECTION_17_3);
}

#[test]
fn draft_specification_clauses_roundtrip() {
    roundtrip(
        r#"#[trap_free]
fn down(n: i53) -> i53 requires n >= 0 ensures result == 0 decreases n {
  if n == 0 { 0 } else { down(n - 1) }
}
test "loops" {
  let mut n = 3
  while n > 0
    invariant n >= 0
    decreases n {
      n -= 1
    }
  for i in 0..3 invariant i < 3 decreases 3 - i { }
}
"#,
    );
}

#[test]
fn draft_ghost_and_property_roundtrip() {
    roundtrip(
        r#"fn sample(n: i53) -> i53 {
  ghost let saved = n
  ghost let check = { assert saved == n }
  n
}

property "sample" {
  ghost let x = 1
  assert sample(x) == 1
}
"#,
    );
}

#[test]
fn recovery_keeps_contextual_properties_after_a_malformed_function() {
    let source = include_str!("../../../../tests/conformance/specification/property_recovery.lsr");
    let mut diags = Diagnostics::new();
    let (file, _) = parse_file(FileId(0), source, 0, &mut diags);
    assert_eq!(diags.error_count(), 2, "{diags:?}");
    let tests = file
        .items
        .iter()
        .filter_map(|item| {
            if let ItemKind::Test(test) = &item.kind {
                Some((test.name.as_str(), test.is_property))
            } else {
                None
            }
        })
        .collect::<Vec<_>>();
    assert_eq!(tests, [("p", true), ("t", false)]);
}
