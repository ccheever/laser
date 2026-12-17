//! @ref LLP 0046.044.008#revision — two-word rows and no edge column.
//! The payload is unrestricted. Only lane one is an optional offset.
use super::*;
use laser_emit_c::emit_writer_trial;
use laser_ir::IrModule;

fn module(s: &str) -> IrModule {
    let beam = laser_syntax::compact::lower(s).unwrap();
    let m = laser_ir::elaborate_k("pairs", &beam, &[], None).0;
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    m
}

fn source() -> String {
    include_str!("../../../../../../examples/direct/linked_pairs.lsrk")
        .replace("fn gather(", "@view_method\nfn gather(")
        .replace(
            "facets no_gc, fuel",
            "facets no_gc, fuel\n  certify no_alloc",
        )
}

#[test]
fn one_possible_origin_for_the_validated_inputs() {
    let mut src = source();
    src.push_str(
        "
@view_method
fn attempt(data:Slice[u32])->u64:
  validated links(data:)
  facets no_gc, fuel
  certify no_alloc
  if not links(data:): return 0
  return gather(data:)
",
    );
    let m = module(&src);
    let plan =
        laser_ir::columns::plan(&m, m.functions.iter().find(|f| f.name == "gather").unwrap())
            .unwrap();
    let check = |m, entry| emit_writer_trial(m, "digest", entry, "gather", &plan).unwrap_err();
    assert!(check(&m, "attempt").contains("revalidate"));
    assert!(check(&m, "digest").contains("@view_method"));
    let other = module(&src.replace(
        "  if not links(data:): return 0\n  return gather(data:)",
        "  return 0",
    ));
    assert!(check(&other, "attempt").contains("does not reach"));
    let mut wrong = plan.clone();
    wrong.lanes.insert(0);
    assert!(emit_writer_trial(&m, "digest", "gather", "gather", &wrong).is_err());
    assert!(emit_writer_trial(&m, "gather", "attempt", "gather", &plan).is_err());
}

#[test]
fn link_the_finished_writer_to_a_one_column_gather() {
    let m = module(&source());
    let code = include_str!("../../../../../../examples/direct/linked_pairs.lsrm")
        .replace("check fields", "reuse fields");
    let mut g = Region::parse(&m, &code).unwrap();
    let sample = g.caller_sample("digest", "[9,2,11,0] => 2").unwrap();
    let (proof, t) = g.direct_caller("digest", LIMIT).unwrap();
    let dir = Scratch::new().unwrap();
    replay_certificate(&dir, &proof).unwrap();
    let (c, rs) =
        emit_writer_trial(&m, "digest", "gather", "gather", g.field_plan().unwrap()).unwrap();
    assert!(rs.contains("record[1] >= self.n0"));
    assert!(!rs.contains("record[0] >= self.n0"));
    assert_eq!(rs.matches("pub unsafe fn").count(), 2);
    let (setup, _) = t
        .driver
        .split_once("#ifdef CALLER\nextern uint64_t laser_probe")
        .unwrap();
    let site = format!(
        r#"
uint64_t laser_inner(const uint64_t *v,const void *const *p){{
    linked();
    arg[0]=4*v[0];
    frame.bounds[0][0]=(uintptr_t)p[0];
    frame.bounds[0][1]=frame.bounds[0][0]+arg[0];
    bind_frame();
    if (entry()>=0 || demand<{} || demand>STATIC_LIMIT) fail("entry");
    return physical(v,p,1);
}}"#,
        sample.steps
    );
    let header = field_link(&t, &c).unwrap();
    let key = blake3_hex(format!("{header}{rs}{site}").as_bytes());
    let name = |s: &str| {
        s.replace("@writer_method", &format!("enter_{key}"))
            .replace("@writer_call", &format!("enter_{key}"))
            .replace("@writer_scan", &format!("rescan_{key}"))
            .replace("@writer_rescan", &format!("rescan_{key}"))
    };
    fs::write(dir.0.join("caller.c"), format!("{header}{}", name(&c))).unwrap();
    fs::write(dir.0.join("site.c"), format!("{header}{setup}{site}")).unwrap();
    fs::write(dir.0.join("leaf.s"), &t.assembly).unwrap();
    let main = r#"
fn main(){
    let mut rows=Vec::new();
    let mut w=CheckedWriter::new(&mut rows,2).unwrap();
    assert_eq!(w.push_data([9,2]),Err(WriterError::Full));
    assert!(w.reserve_data(1));
    w.push_data([9,2]).unwrap();
    assert!(w.reserve_data(1));
    for bad in [1,4] {assert_eq!(w.push_data([11,bad]),Err(WriterError::Invalid));}
    w.push_data([11,0]).unwrap();
    let v=w.finish().unwrap();
    unsafe {assert_eq!(v.enter().unwrap(),2);assert_eq!(v.rescan().unwrap(),2);}
    assert_eq!(rows,[[9,2],[11,0]]);
    rows.clear();
    let mut w=CheckedWriter::new(&mut rows,2).unwrap();
    w.push_data([11,0]).unwrap();
    assert!(w.finish().is_none());
}
"#;
    fs::write(
        dir.0.join("writer.rs"),
        format!("{}\n{}{main}", laser_emit_c::emit_rust_ffi(&m), name(&rs)),
    )
    .unwrap();
    for (cmd, args) in [
        (
            "clang",
            &[
                "-O2",
                "-mno-red-zone",
                "-fno-strict-aliasing",
                "-c",
                "caller.c",
                "site.c",
                "leaf.s",
            ][..],
        ),
        (
            "rustc",
            &[
                "--edition=2024",
                "-O",
                "writer.rs",
                "-C",
                "link-arg=caller.o",
                "-C",
                "link-arg=site.o",
                "-C",
                "link-arg=leaf.o",
            ][..],
        ),
        ("./writer", &[][..]),
    ] {
        let result = Command::new(cmd)
            .args(args)
            .current_dir(&dir.0)
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{cmd}: {}",
            String::from_utf8_lossy(&result.stderr)
        );
    }
}

// @ref LLP 0046.044.010#revision — a pair unrelated to liveness.
// Use distinguishable link probes here. The Ibex3 test independently
// checks the two real bodies, including their final machine words.
#[test]
fn writer_family_is_one_loan_with_distinct_named_sites() {
    use laser_emit_c::{WriterMember, emit_writer_family};
    let src = source()
        + "
@view_method
fn size(data:Slice[u32])->u64:
  validated links(data:)
  facets no_gc, fuel
  certify no_alloc
  return as_u64(data.len)

pub fn length(data:Slice[u32])->u64:
  facets no_gc, fuel
  certify no_alloc
  if not links(data:): return 0
  return size(data:)
";
    let m = module(&src);
    let plan = |name| {
        laser_ir::columns::plan(&m, m.functions.iter().find(|f| f.name == name).unwrap()).unwrap()
    };
    let a = plan("gather");
    let b = plan("size");
    assert_ne!(a, b);
    let first = WriterMember {
        caller: "digest",
        entry: "gather",
        region: "gather",
        plan: &a,
    };
    let second = WriterMember {
        caller: "length",
        entry: "size",
        region: "size",
        plan: &b,
    };
    let members = [first, second];
    let (cs, mut rust) = emit_writer_family(&m, &members).unwrap();
    assert_eq!(rust.matches("pub struct CheckedWriter").count(), 1);
    assert!(emit_writer_family(&m, &[first, first]).is_err());
    assert!(emit_writer_family(&m, &[first, WriterMember { plan: &a, ..second }]).is_err());
    assert!(
        emit_writer_family(
            &m,
            &[
                WriterMember {
                    caller: "length",
                    ..first
                },
                WriterMember {
                    caller: "digest",
                    ..second
                }
            ]
        )
        .is_err()
    );
    let indirect = module(
        &(src.replace("return as_u64(data.len)", "return helper(data:)")
            + "
fn helper(data:Slice[u32])->u64:
  validated links(data:)
  facets no_gc, fuel
  certify no_alloc
  return gather(data:)
"),
    );
    assert!(
        emit_writer_family(&indirect, &members)
            .unwrap_err()
            .contains("only its own")
    );
    let dir = Scratch::new().unwrap();
    for (i, (member, unit)) in members.iter().zip(cs).enumerate() {
        let name = member.entry;
        let c = unit
            .replace(&format!("@writer_method_{name}@"), &format!("call_{name}"))
            .replace(&format!("@writer_scan_{name}@"), &format!("scan_{name}"));
        assert!(!c.contains("@writer_"));
        rust = rust
            .replace(&format!("@writer_call_{name}@"), &format!("call_{name}"))
            .replace(&format!("@writer_rescan_{name}@"), &format!("scan_{name}"));
        let source = format!(
            "#define LASER_ROW_INNER inner_{i}\n#define laser_outer outer_{i}\n{c}
uint64_t laser_inner(const uint64_t *v,const void *const *p){{return v[0]+{i};}}"
        );
        fs::write(dir.0.join(format!("unit{i}.c")), source).unwrap();
    }
    assert!(!rust.contains("@writer_"));
    let body = r#"
fn main() {
    let mut rows=Vec::with_capacity(1);
    let mut w=CheckedWriter::new(&mut rows,1).unwrap();
    w.push_data([8,0]).unwrap();
    let v=w.finish().unwrap();
    unsafe {
        assert_eq!(v.enter_size().unwrap(),3);
        assert_eq!(v.enter_gather().unwrap(),2);
        assert_eq!(v.rescan_gather().unwrap(),2);
        assert_eq!(v.rescan_size().unwrap(),3);
    }
}"#;
    fs::write(
        dir.0.join("client.rs"),
        format!("{}\n{rust}\n{body}", laser_emit_c::emit_rust_ffi(&m)),
    )
    .unwrap();
    for (cmd, args) in [
        (
            "clang",
            &["-O2", "-fno-strict-aliasing", "-c", "unit0.c", "unit1.c"][..],
        ),
        (
            "rustc",
            &[
                "--edition=2024",
                "client.rs",
                "-C",
                "link-arg=unit0.o",
                "-C",
                "link-arg=unit1.o",
            ],
        ),
        ("./client", &[][..]),
    ] {
        let out = Command::new(cmd)
            .args(args)
            .current_dir(&dir.0)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{cmd}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}
