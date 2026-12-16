//! @ref LLP 0043.014#trial-revision — compare independent values with projected loans.
use super::{LASER, Trial};
use laser_ir::IrStmt;

const ORDERS: &str = r#"
record Q:
  a:FixedArray[u32,4]
  b:FixedArray[u32,4]
  c:FixedArray[u32,2]
  k:u32

fn make() -> Q:
  return Q(a:fixed_new(),b:fixed_new(),c:fixed_new(),k:0)

fn next(edit q:Q) -> u32:
  q=make()
  q.a[1]=7
  q.k=3
  return 1

fn write(edit q:Q) -> u32:
  q.a[0]=6
  q.b[1]=11
  q.k=4
  return 9

fn set_word(edit s:Slice[u32]) -> bool:
  s[0]=31
  return true

fn child(edit q:Q) -> bool:
  let v=q.b.as_mut_slice()
  let w=v.tail_mut(1)
  return set_word(edit s:w.tail_mut(1).take_mut(1))

fn advance(edit i:u32) -> u32:
  i=2
  return 9

fn digit(edit q:Q,x:u32) -> u32:
  q.k=q.k*10+x
  return x

fn sample(old:FixedArray[u32,4], n:u32) -> bool:
  return old[1]==9 and n==1

@export_abi
pub fn run() -> bool:
  var q=make()
  q.a[1]=77
  let save=q
  let buffer=q.a
  if q.a[next(edit q:)]!=7: return false
  if q.k!=3 or save.a[1]!=77 or buffer[1]!=77: return false
  q.a[next(edit q:)]=write(edit q:)
  if q.k!=4 or q.a[1]!=9 or q.a[0]!=6 or q.b[1]!=11: return false
  let old=q
  if not child(edit q:): return false
  if old.b[2]!=0 or q.b[2]!=31 or q.b[1]!=11: return false
  if not sample(old:q.a,n:next(edit q:)): return false
  if q.a[1]!=7 or q.b[2]!=0 or q.c.len!=2: return false
  var i:u32=1
  q.a[i]=advance(edit i:)
  if q.a[1]!=9 or q.a[2]!=0 or i!=2: return false
  q.a[3]=next(edit q:)
  if q.a[1]!=7 or q.a[3]!=1 or q.k!=3: return false
  q.k=0
  q.a[digit(edit q:,x:1)]=digit(edit q:,x:2)
  if q.k!=12 or q.a[1]!=2: return false
  let copied=q.a
  q.a[1]=q.k
  q.a[0]=q.a[1]
  if copied[1]!=2 or q.a[0]!=12: return false
  let view=q.a.as_mut_slice()
  let child_view=view.tail_mut(1)
  child_view[0]=19
  view[0]=17
  if q.a[0]!=17 or q.a[1]!=19: return false
  q.k=7
  return q.a.set(0,2) and q.a[0]==2 and q.k==7

pub fn test_orders() -> bool:
  return run()
"#;

#[test]
fn stores_target_the_current_record_and_propagate_child_offsets() {
    let t = Trial::new("projection");
    t.write("order.lsrk", ORDERS);
    t.run(LASER, &["test", "order.lsrk"], true);
    t.run(
        LASER,
        &[
            "build",
            "order.lsrk",
            "--release",
            "--lean",
            "--target=wasm32",
            "-o",
            "a.wasm",
        ],
        true,
    );
    t.run("node",&["-e",r#"
const e=new WebAssembly.Instance(new WebAssembly.Module(require('fs').readFileSync('a.wasm'))).exports
const p=e.memory.grow(1)*65536
if(e.laser_run(p)!==0 || new Uint8Array(e.memory.buffer)[p]!==1) throw Error("wrong projection")
"#],true);
}

fn base() -> &'static str {
    ORDERS.split_once("fn next").unwrap().0
}

#[test]
fn a_field_loan_conflicts_with_the_whole_root() {
    let t = Trial::new("lock");
    let intro = format!(
        "{}fn replace(edit q:Q) -> u32:\n  q=make()\n  return 1\nfn combine(edit s:Slice[u32],k:u32) -> bool:\n  return true\nfn first(k:u32,edit s:Slice[u32]) -> bool:\n  return true\nfn both(edit q:Q,s:Slice[u32]) -> bool:\n  return true\nfn other(s:Slice[u32],edit q:Q) -> bool:\n  return true\npub fn test_busy() -> bool:\n  var q=make()\n  ",
        base()
    );
    // Earlier scalars are saved before taking a later exclusive loan.
    t.write(
        "busy.lsrk",
        &format!("{intro}return first(k:q.k,edit s:q.a.as_mut_slice())\n"),
    );
    t.run(LASER, &["check", "busy.lsrk"], true);
    for code in [
        "let v=q.a.as_slice()\n  q.k=3\n  let keep=v.len",
        "let v=q.a.as_slice()\n  q.b[1]=4\n  let keep=v.len",
        "let v=q.a.as_slice()\n  q=make()\n  let keep=v.len",
        "let v=q.a.as_mut_slice()\n  let n=q.b[1]\n  let keep=v.len",
        "let v=q.a.as_mut_slice()\n  let n=q.a.len\n  let keep=v.len",
        "let v=q.a.as_mut_slice()\n  let w=v.tail_mut(1)\n  v[0]=3\n  let keep=w.len",
        "let v=q.a.as_slice().at(replace(edit q:))",
        "let v=combine(edit s:q.a.as_mut_slice(),k:q.k)",
        "let v=both(edit q:,s:q.a.as_slice())",
        "let v=other(s:q.a.as_slice(),edit q:)",
    ] {
        t.write("busy.lsrk", &format!("{intro}{code}\n  return true\n"));
        let log = t.run(LASER, &["check", "busy.lsrk"], false);
        assert!(log.contains("LSR1003"), "{log} {code}");
    }
}

#[test]
fn layout_and_borrowing_are_private() {
    let t = Trial::new("closed");
    let good = "record Full:\n  data:FixedArray[u8,4088]\n  x:u64\n";
    t.write("decl.lsrk", good);
    t.run(LASER, &["check", "decl.lsrk"], true);
    for expr in [
        "make().a[0]",
        "make().a.len",
        "make().a.as_slice()",
        "make().a.as_mut_slice()",
        "q.a.len()",
        "q.a.eq_at(0,q.b.as_slice())",
    ] {
        let source = format!(
            "{}fn bad() -> u32:\n  var q=make()\n  let n={expr}\n  return 0\n",
            base()
        );
        t.write("decl.lsrk", &source);
        t.run(LASER, &["check", "decl.lsrk"], false);
    }
    for source in [
        good.replace("4088", "4089"),
        good.replace("4088", "0"),
        good.replace("x:u64", "x:bool"),
        good.replace("x:u64", "data:u64"),
        good.replace("record", "slab"),
        format!("pub {good}"),
        format!("{}sum Opt:\n  Empty\n  Some(value:Q)\n", base()),
        format!("{}record Bad:\n  nested:Q\n", base()),
        format!(
            "{}fn bad(q:Q) -> Slice[u32]:\n  return q.a.as_slice()\n",
            base()
        ),
        format!("{}pub fn bad(q:Q) -> u32:\n  return q.k\n", base()),
        format!(
            "{}owner Store:\n  saved:Q=make()\n  fn size() -> u32:\n    return saved.k\n",
            base()
        ),
        format!(
            "{}fn bad() -> u32:\n  let q=make()\n  q.a[0]=2\n  return 0\n",
            base()
        ),
        format!(
            "{}fn bad() -> u32:\n  var q=make()\n  q.a[0]+=2\n  return 0\n",
            base()
        ),
        format!(
            "{}fn bad() -> u32:\n  var a:Arena[Q]=arena_new(0)\n  return a.len\n",
            base()
        ),
    ] {
        t.write("decl.lsrk", &source);
        t.run(LASER, &["check", "decl.lsrk"], false);
    }
}

#[test]
fn projection_identity_and_bounds_come_from_the_declaration() {
    let t = Trial::new("projection-bounds");
    let source = format!(
        "{}pub fn read() -> u32:\n  facets no_gc, fuel\n  certify no_trap\n  let q=Q(a:fixed_new(),b:fixed_new(),c:fixed_new(),k:0)\n  return q.a[2]\n",
        base()
    );
    t.write("project.lsrk", &source);
    t.run(LASER, &["verify", "project.lsrk", "--lean"], true);
    let slots = (0..38)
        .map(|i| format!("  let slot{i}:FixedArray[u8,1]=fixed_new()\n"))
        .collect::<String>();
    t.write(
        "project.lsrk",
        &source.replace("  let q=Q", &format!("{slots}  let q=Q")),
    );
    let log = t.run(LASER, &["verify", "project.lsrk", "--lean"], false);
    assert!(log.contains("failed certify no_trap"), "{log}");
    let bad = source.replace("q.a[2]", "q.c[2]");
    t.write("project.lsrk", &bad);
    let log = t.run(LASER, &["verify", "project.lsrk", "--lean"], false);
    assert!(log.contains("failed certify no_trap"), "{log}");
    t.write(
        "project.lsrk",
        &(bad.replace("  certify no_trap\n", "")
            + "pub fn test_bad() -> bool:\n  return read()==0\n"),
    );
    assert!(
        t.run(LASER, &["test", "project.lsrk"], false)
            .to_lowercase()
            .contains("bounds")
    );
    let build = |text: &str| {
        let beam = laser_syntax::compact::lower(text).unwrap();
        let m = laser_ir::elaborate_k("project", &beam, &[], None).0;
        assert!(!m.has_errors(), "{:?}", m.diagnostics);
        m
    };
    let m = build(&source);
    let hash =
        |m: &laser_ir::IrModule| laser_sunfish::SunfishCache::compute_normalized_ir_hash(m, &[]);
    assert_ne!(hash(&m), hash(&build(&source.replace("q.a[2]", "q.b[2]"))));
    for index in [None, Some(3), Some(99)] {
        let mut bad = m.clone();
        for s in &mut bad.functions.last_mut().unwrap().body {
            if let IrStmt::FixedAsSlice { field, .. } = s {
                *field = index;
            }
        }
        assert!(bad.validate_record_slots().is_err());
        assert!(laser_verify::build_module_lsrw(&bad, "i", "s").0.is_empty());
    }
    let mut stale = m.clone();
    stale.records[0].fields[3].offset = 0;
    assert!(stale.validate_record_slots().is_err());
    assert!(
        laser_verify::build_module_lsrw(&stale, "i", "s")
            .0
            .is_empty()
    );
    let mut stale = m.clone();
    stale.records[0].fields[0].ty = laser_ir::Ty::FixedArray {
        elem: laser_ir::ScalarTy::I32,
        len: 4,
    };
    assert!(stale.validate_record_slots().is_err());
}

#[test]
fn replacing_a_count_revokes_the_guard_and_rhs_traps_precede_the_store() {
    let t = Trial::new("field-traps");
    let setup = ORDERS.split_once("@export_abi").unwrap().0;
    let changed = r#"pub fn bad() -> u32:
  facets no_gc, fuel
  certify no_trap
  var q=make()
  if q.k>=q.c.len: return 1
  let n=write(edit q:)
  return q.c[q.k]

pub fn test_bad() -> bool:
  return bad()==0
"#;
    let slots = (0..38)
        .map(|i| format!("  let storage{i}:FixedArray[u8,1]=fixed_new()\n"))
        .collect::<String>();
    for pad in ["", slots.as_str()] {
        let source =
            setup.to_owned() + &changed.replace("  var q=make()", &format!("{pad}  var q=make()"));
        t.write("stale.lsrk", &source);
        let log = t.run(LASER, &["verify", "stale.lsrk", "--lean"], false);
        assert!(log.contains("failed certify no_trap"), "{log}");
        let beam = laser_syntax::compact::lower(&source).unwrap();
        let mut m = laser_ir::elaborate_k("stale", &beam, &[], None).0;
        assert!(!m.has_errors());
        laser_verify::verify_module(&mut m);
        let f = m.functions.iter().find(|f| f.name == "bad").unwrap();
        let loads = f
            .body
            .iter()
            .filter_map(|s| match s {
                IrStmt::SliceLoad {
                    slice, unchecked, ..
                } => Some((*slice, *unchecked)),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(loads.len(), 1);
        assert!(!loads[0].1);
        let schedules = laser_verify::build_module_trace_schedules(&m);
        assert_eq!(
            schedules[&f.id].tracked_lens.contains(&loads[0].0),
            pad.is_empty()
        );
        t.write("stale.lsrk", &source.replace("  certify no_trap\n", ""));
        let log = t.run(LASER, &["test", "stale.lsrk"], false);
        assert!(
            log.contains("Trap(Bounds") && log.matches("test_bad 1 0").count() == 2,
            "{log}"
        );
    }
    let rhs = r#"fn divide(edit q:Q,x:u32) -> u32:
  q.b[0]=11
  return 10/x

pub fn test_bad() -> bool:
  var q=make()
  q.c[2]=divide(edit q:,x:0)
  return true
"#;
    t.write("rhs.lsrk", &(setup.to_owned() + rhs));
    let log = t.run(LASER, &["test", "rhs.lsrk"], false);
    assert!(
        log.contains("Trap(DivByZero)") && log.matches("test_bad 3 0").count() == 2,
        "{log}"
    );
    let index = rhs.replace("q.c[2]=", "q.c[q.a[4]]=");
    t.write("rhs.lsrk", &(setup.to_owned() + &index));
    let log = t.run(LASER, &["test", "rhs.lsrk"], false);
    assert!(
        log.contains("Trap(Bounds") && log.matches("test_bad 1 0").count() == 2,
        "{log}"
    );
}

#[test]
fn only_a_direct_field_store_preserves_a_guarded_count() {
    let t = Trial::new("guarded-field");
    let source = r#"record Queue:
  buf:FixedArray[u8,16]
  count:u32

fn change(edit q:Queue) -> u8:
  q.count=4294967295
  return 4

fn index(edit q:Queue) -> u32:
  q.count=4294967295
  return 0

pub fn offer(n:u32, x:u8) -> bool:
  facets no_gc, fuel
  certify no_trap
  var q=Queue(buf:fixed_new(),count:n)
  if q.count>=q.buf.len: return false
  q.buf[q.count]=x
  q.count+=1
  return true
"#;
    for (text, sites) in [
        (source.to_owned(), "2/2"),
        (source.replace("  q.count+=1\n", ""), "1/1"),
    ] {
        t.write("count.lsrk", &text);
        let log = t.run(LASER, &["verify", "count.lsrk", "--lean"], true);
        assert!(
            log.contains(&format!("fn offer: {sites} checks deleted")),
            "{log}"
        );
    }
    for store in ["q.buf[q.count]=change(edit q:)", "q.buf[index(edit q:)]=x"] {
        let text = source.replace("q.buf[q.count]=x", store);
        t.write("count.lsrk", &text);
        let log = t.run(LASER, &["verify", "count.lsrk", "--lean"], false);
        assert!(log.contains("failed certify no_trap"), "{log}");
        t.write(
            "count.lsrk",
            &(text.replace("  certify no_trap\n", "")
                + "\npub fn test_bad() -> bool:\n  return offer(n:0,x:1)\n"),
        );
        let log = t.run(LASER, &["test", "count.lsrk"], false);
        assert!(log.contains("Overflow"), "{log}");
    }
}
