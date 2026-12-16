//! @ref LLP 0045.000#second-review — checked execution across the
//! application boundary and ordinary access after a predicate.
use super::{LASER, Trial};

const SOURCE: &str = r#"const ROM: Slice[u8]=
  b"//\0" // counted
  b"1\\"
  b"\xff\""

fn in_range(lo,x,hi:f64)->bool:
  return lo<=x<hi

fn marked(edit calls:u32)->u32:
  calls+=1
  return 3

pub fn read(a:Slice[u8],i:u32)->bool:
  facets no_gc
  certify no_alloc
  let n=a.len
  return 0<=i<n and i in (0,1,3) and a[i]==255

pub fn test_read()->bool:
  if read(a:b"",i:0) or read(a:b"x",i:0xffffffff): return false
  if not read(a:b"x\xff",i:1): return false
  if ROM.len!=7 or ROM.read_u16_le(2)!=0x3100: return false
  return ROM[4]==92 and ROM[5]==255 and ROM[6]==34

pub fn test_conditions()->bool:
  var calls:u32=0
  let i=marked(edit calls:)
  if i in (0,1) and marked(edit calls:)==3: return false
  if 0<=i<3 and marked(edit calls:)==3: return false
  if not i in (1,3,7) or calls!=1: return false
  if 4<=i<=3 or 3<i<=4 or 3<=i<3: return false
  if not 2<i<4 or not 3<=i<=3: return false
  let neg=f64_from_bits(0x8000000000000000)
  let nan=f64_from_bits(0x7ff8000000000001)
  return in_range(lo:0.0,x:neg,hi:1.0) and not in_range(lo:neg,x:nan,hi:1.0)
"#;

#[test]
fn checked_predicates_and_rom() {
    let t = Trial::new("predicate-results");
    t.write("decision.lsrk", SOURCE);
    let log = t.run(LASER, &["test", "decision.lsrk", "--json"], true);
    assert!(log.contains("\"passed\":2"), "{log}");
    t.run(
        LASER,
        &[
            "build",
            "decision.lsrk",
            "--release",
            "--lean",
            "--target=wasm32",
            "-o",
            "decision.wasm",
        ],
        true,
    );

    let flat = SOURCE.replace(
        "=\n  b\"//\\0\" // counted\n  b\"1\\\\\"\n  b\"",
        "=b\"//\\01\\\\",
    );
    assert_ne!(flat, SOURCE);
    let ir = |src: &str| {
        t.build(src, true)
            .split("\"ir_hash\":\"")
            .nth(1)
            .unwrap()
            .split('"')
            .next()
            .unwrap()
            .to_owned()
    };
    assert_eq!(ir(SOURCE), ir(&flat));
    assert_ne!(ir(SOURCE), ir(&flat.replace("\\xff", "\\xfe")));
    t.build(&SOURCE.replace("i in (0,1,3)", "i in (0,nan,3)"), false);
    t.build(&SOURCE.replace("i in (0,1,3)", "i in (0,a,3)"), false);
    assert!(
        t.build(
            &SOURCE.replace("marked(edit calls:)", "marked(calls:)"),
            false
        )
        .contains("mutates calls")
    );
}

#[test]
fn private_rows_through_an_import() {
    let t = Trial::new("import-table");
    t.write("table.lsrk", "const DATA: Slice[u8]=\n  b\"a\"\n  b\"b\"\npub fn word()->u32:\n  return DATA.read_u16_le(0)\n");
    t.write(
        "caller.lsrk",
        "from \"table.lsrk\" import word\npub fn test_pair()->bool:\n  return word()==0x6261\n",
    );
    t.run(LASER, &["test", "caller.lsrk", "--json"], true);
}
