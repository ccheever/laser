//! Rust oracle for plan-level account classification over compiled apps.
//!
//! usage: corpus RUST_TREE OUT
//!
//! Compiles every app under apps/ and the account fixtures of the
//! contract tests with the pinned compiler. For each plan, and for
//! variants that rename one resource's source to exactAccount, one
//! fetch header to Authorization, or one Send's source string to
//! exactAccount, it records the encoded plan beside Rust's
//! needs_account_classification, account_call and resource_sources.
//! A variant Rust cannot decode again is skipped. Ten synthetic plans
//! built with PlanBuilder reach the paths no compiled app does: each
//! kind of dependency edge, a runner-owned dependent, an outer frame, a
//! secret header and a credentialed fetch no resource asks.
use exact_plan::asm::Asm;
use exact_plan::builder::PlanBuilder;
use exact_plan::{
    ActionsId, Code, Plan, RegionKind, ResourceSource, ResourcesId, SequencesRow, SlotsId, StrId,
    TypeKind, TypesId, Value,
};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

fn put(out: &mut Vec<u8>, b: &[u8]) {
    out.extend((b.len() as u32).to_le_bytes());
    out.extend(b);
}

fn kind(s: ResourceSource) -> [u8; 2] {
    match s {
        ResourceSource::Ordinary => [0, 0],
        ResourceSource::Runner => [1, 1],
        ResourceSource::Account => [2, 0],
        ResourceSource::CredentialedFetch => [3, 0],
        ResourceSource::AccountDependent { host_owned } => [4, u8::from(host_owned)],
    }
}

fn record(out: &mut Vec<u8>, name: &str, plan: &Plan) -> bool {
    let bytes = plan.encode();
    let Ok(plan) = Plan::decode(&bytes) else {
        return false;
    };
    put(out, name.as_bytes());
    put(out, &bytes);
    out.push(u8::from(plan.needs_account_classification()));
    match plan.account_call() {
        Some(call) => put(out, call.as_bytes()),
        None => out.extend(u32::MAX.to_le_bytes()),
    }
    let sources = plan.resource_sources();
    out.extend((sources.len() as u32).to_le_bytes());
    for s in sources {
        out.extend(kind(s));
    }
    true
}

fn intern(plan: &mut Plan, s: &str) -> StrId {
    plan.strings.push(s);
    StrId((plan.strings.len() - 1) as u32)
}

// The source string of every Send in every code unit.
fn send_sources(plan: &Plan) -> Vec<u32> {
    let mut ids = vec![];
    plan.each_code(&mut |code| {
        for ins in exact_plan::bytecode::instructions(plan.code(code)).flatten() {
            if ins.op == exact_plan::Opcode::Send {
                ids.push(ins.args[1] as u32);
            }
        }
    });
    ids.sort();
    ids.dedup();
    ids
}

fn variants(out: &mut Vec<u8>, name: &str, base: &Plan) -> usize {
    let mut n = usize::from(record(out, name, base));
    for i in 0..base.resources.len().min(6) {
        let mut p = base.clone();
        let id = intern(&mut p, "exactAccount");
        p.resources[i].source = id;
        n += usize::from(record(out, &format!("{name}#resource{i}"), &p));
    }
    let headers: Vec<usize> = base
        .fetches
        .iter()
        .flat_map(|f| f.headers.start as usize..(f.headers.start + f.headers.len) as usize)
        .take(3)
        .collect();
    for (k, j) in headers.into_iter().enumerate() {
        let mut p = base.clone();
        let id = intern(&mut p, if k % 2 == 0 { "Authorization" } else { "cookie" });
        p.fetch_parts[j].name = id;
        n += usize::from(record(out, &format!("{name}#header{j}"), &p));
    }
    for id in send_sources(base).into_iter().take(3) {
        let mut p = base.clone();
        p.strings.set(id as usize, "exactAccount");
        n += usize::from(record(out, &format!("{name}#send{id}"), &p));
    }
    n
}

/// A plan with one account resource `acct`, a string type and a derive
/// reading the account.
struct Base {
    b: PlanBuilder,
    string: TypesId,
    acct: ResourcesId,
    reads_acct: exact_plan::DerivesId,
}

fn base() -> Base {
    let mut b = PlanBuilder::new(0, 1);
    let string = b.primitive(TypeKind::String);
    let acct = b.resource("acct", "exactAccount", &[], string, None);
    let mut a = Asm::new();
    a.load_resource(acct);
    let body = b.code(a);
    let reads_acct = b.derive("signedIn", string, body);
    Base { b, string, acct, reads_acct }
}

fn code(b: &mut PlanBuilder, f: impl FnOnce(&mut Asm)) -> Code {
    let mut a = Asm::new();
    f(&mut a);
    b.code(a)
}

fn constant(b: &mut PlanBuilder) -> Code {
    b.constant(&Value::str(""))
}

/// A slot `name` and an ordinary resource `feed` whose argument reads it.
fn read_slot(x: &mut Base, name: &str) -> SlotsId {
    let init = constant(&mut x.b);
    let slot = x.b.slot(name, x.string, init);
    let arg = code(&mut x.b, |a| {
        a.load_slot(slot);
    });
    x.b.resource(&format!("{name}Feed"), &format!("{name}Source"), &[arg], x.string, None);
    slot
}

/// An action writing `slot` with `body`.
fn writer(x: &mut Base, name: &str, slot: SlotsId, body: Code) -> ActionsId {
    x.b.action(name, &[], &[slot], body)
}

fn synthetic() -> Vec<(&'static str, Result<Plan, String>)> {
    let mut plans = vec![];
    let finish = |b: PlanBuilder| b.finish().map_err(|e| format!("{e:?}"));
    // A runner-owned resource reading the account stays host-owned.
    let mut x = base();
    let d = x.reads_acct;
    let arg = code(&mut x.b, |a| {
        a.load_derive(d);
    });
    x.b.resource("clock", "exactTime", &[arg], x.string, None);
    x.b.resource("plain", "feed", &[arg], x.string, None);
    plans.push(("synthetic/host", finish(x.b)));
    // A timer gated on the account runs an action that writes a slot.
    let mut x = base();
    let slot = read_slot(&mut x, "ticked");
    let body = constant(&mut x.b);
    let action = writer(&mut x, "tick", slot, body);
    let timer = x.b.timer(1000, action, false);
    let d = x.reads_acct;
    let gate = code(&mut x.b, |a| {
        a.load_derive(d);
    });
    x.b.set_timer_gate(timer, Some(gate), None);
    plans.push(("synthetic/timer", finish(x.b)));
    // A sequence gated on the account ends in an action that writes a slot.
    let mut x = base();
    let slot = read_slot(&mut x, "ended");
    let body = constant(&mut x.b);
    let action = writer(&mut x, "end", slot, body);
    let d = x.reads_acct;
    let gate = code(&mut x.b, |a| {
        a.load_derive(d);
    });
    let c = constant(&mut x.b);
    let name = x.b.str("song");
    x.b.sequence(SequencesRow {
        name,
        gated: true,
        gate,
        keyed: false,
        key: c,
        tracks: c,
        bpm: c,
        from: c,
        count_in: c,
        clock: c,
        clock_out: c,
        ended: Some(action),
    });
    plans.push(("synthetic/sequence", finish(x.b)));
    // A send to the account's host scopes the reply, whose then action
    // writes a slot.
    let mut x = base();
    let slot = read_slot(&mut x, "then");
    let optional = x.b.option(x.string);
    let init = x.b.constant(&Value::Option(None));
    let reply = x.b.slot("reply", optional, init);
    let m = x.b.mutation("signIn", reply, x.string);
    let source = x.b.str("exactSignIn");
    let body = code(&mut x.b, |a| {
        a.send(m, source, 0);
    });
    x.b.action("send", &[], &[], body);
    let body = constant(&mut x.b);
    let then = writer(&mut x, "after", slot, body);
    x.b.set_mutation_then(m, then);
    plans.push(("synthetic/then", finish(x.b)));
    // An action the account gates sends to an ordinary source; a resource
    // reads the reply's pending state.
    let mut x = base();
    let optional = x.b.option(x.string);
    let init = x.b.constant(&Value::Option(None));
    let reply = x.b.slot("reply", optional, init);
    let m = x.b.mutation("save", reply, x.string);
    let source = x.b.str("saveSource");
    let body = code(&mut x.b, |a| {
        a.send(m, source, 0);
    });
    let action = x.b.action("save", &[], &[], body);
    let timer = x.b.timer(1000, action, false);
    let d = x.reads_acct;
    let gate = code(&mut x.b, |a| {
        a.load_derive(d);
    });
    x.b.set_timer_gate(timer, Some(gate), None);
    let arg = code(&mut x.b, |a| {
        a.op(exact_plan::Opcode::PendingMutation, &[exact_plan::asm::Arg::Idx(m.0)]);
    });
    x.b.resource("saving", "savingSource", &[arg], x.string, None);
    plans.push(("synthetic/reply", finish(x.b)));
    // Refreshing the account resource is not a read of it.
    let mut x = base();
    let slot = read_slot(&mut x, "refreshed");
    let acct = x.acct;
    let body = code(&mut x.b, |a| {
        a.refresh(acct);
    });
    writer(&mut x, "refresh", slot, body);
    plans.push(("synthetic/refresh", finish(x.b)));
    // A resource whose placeholder is the account resource.
    let mut x = base();
    let r = x.b.resource("shown", "shownSource", &[], x.string, None);
    let acct = x.acct;
    x.b.set_resource_placeholder(r, acct);
    plans.push(("synthetic/placeholder", finish(x.b)));
    // A paged resource whose next page reads the account.
    let mut x = base();
    let paged = x.b.list_with_maximum(x.string, core::num::NonZeroU32::new(10));
    let r = x.b.resource("pages", "pagesSource", &[], paged, None);
    let d = x.reads_acct;
    let next = code(&mut x.b, |a| {
        a.load_derive(d);
    });
    let key = exact_plan::bytecode::page_query_key(x.b.plan(), r, next).expect("a page key");
    let key = x.b.code(key);
    let string = x.string;
    x.b.resource_pages(r, string, key, next, 10);
    plans.push(("synthetic/pages", finish(x.b)));
    // An item one frame out: the outer region's subject reads the account.
    let mut x = base();
    let acct = x.acct;
    let outer_subject = code(&mut x.b, |a| {
        a.load_resource(acct);
    });
    let k = constant(&mut x.b);
    let (_, outer) = x.b.region(RegionKind::Each, None, None, 0, outer_subject, k, 1);
    let inner_subject = constant(&mut x.b);
    let (_, inner) = x.b.region(RegionKind::Each, None, Some(outer[0]), 0, inner_subject, k, 1);
    let init = code(&mut x.b, |a| {
        a.load_item(1);
    });
    let slot = x.b.slot("outerItem", x.string, init);
    x.b.set_slot_owner(slot, inner[0]);
    let arg = code(&mut x.b, |a| {
        a.load_slot(slot);
    });
    x.b.resource("framed", "framedSource", &[arg], x.string, None);
    plans.push(("synthetic/frame", finish(x.b)));
    // A credentialed fetch no resource asks, and a secret header one does.
    let mut b = PlanBuilder::new(0, 1);
    let string = b.primitive(TypeKind::String);
    let other = b.source("other", &[], string);
    b.fetch(other, "GET", "https://x.example/o", "https://x.example", &[], &[("Authorization", "Bearer t")], "", "", "");
    let feed = b.source("feed", &[], string);
    b.fetch(feed, "GET", "https://x.example/f", "https://x.example", &[], &[("X-Key", "{secret:key}")], "", "", "");
    b.resource("feed", "feed", &[], string, None);
    plans.push(("synthetic/credentials", finish(b)));
    let mut b = PlanBuilder::new(0, 1);
    let string = b.primitive(TypeKind::String);
    let other = b.source("other", &[], string);
    b.fetch(other, "GET", "https://x.example/o", "https://x.example", &[], &[("cookie", "c=1")], "", "", "");
    b.resource("feed", "feed", &[], string, None);
    plans.push(("synthetic/unasked", finish(b)));
    plans
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let tree = PathBuf::from(&args[1]);
    let mut paths: Vec<PathBuf> = fs::read_dir(tree.join("apps"))
        .unwrap()
        .filter_map(|e| Some(e.ok()?.path().join("app.contract")))
        .filter(|p| p.is_file())
        .collect();
    paths.push(tree.join("contract/tests/fixtures/account/app.contract"));
    paths.sort();
    let mut out = vec![];
    let (mut plans, mut failed) = (0, 0);
    for path in &paths {
        let name = path.parent().unwrap().strip_prefix(&tree).unwrap().display().to_string();
        let plan = match contract::compile_path_ported(path) {
            Ok(contract::PortCompiled::Ordinary(plan, _)) => plan,
            Ok(contract::PortCompiled::Collection(c)) => c.plan.plan().clone(),
            Err(_) => {
                failed += 1;
                eprintln!("skip {name}: does not compile");
                continue;
            }
        };
        plans += variants(&mut out, &name, &plan);
    }
    let dependent = tree.join("contract/tests/fixtures/account/dependent.contract");
    let plan = contract::compile(&fs::read_to_string(&dependent).unwrap()).unwrap();
    plans += variants(&mut out, "contract/tests/fixtures/account/dependent", &plan);
    for (name, plan) in synthetic() {
        match plan {
            Ok(plan) => {
                assert!(record(&mut out, name, &plan), "{name} does not decode again");
                plans += 1;
            }
            Err(e) => panic!("{name}: {e}"),
        }
    }
    fs::File::create(Path::new(&args[2])).unwrap().write_all(&out).unwrap();
    println!("{plans} plans from {} sources, {failed} sources did not compile", paths.len() + 1);
}
