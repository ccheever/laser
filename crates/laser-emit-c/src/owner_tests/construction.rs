//! @ref LLP 0044.008#revision-for-reuse — exercise the compiled slot lifecycle.
use super::*;
use laser_ir::{IrStmt, ScalarTy, Ty};

const SOURCE: &str = r#"record Row:
  word:u64
  mark:u8

owner Ring:
  rows:Arena[Row]=arena_new(1040)
  bytes:Arena[u8]=arena_new(0)
  count:u32=7
  fixed:FixedArray[u8,2]=fixed_new()

  fn put(x:u64) -> bool:
    return rows.push(Row(word:x,mark:93))

  fn number() -> u32:
    return rows.len

  fn read(i:u32) -> u64:
    let r=rows.at(i)
    if r.mark!=93: return 0
    return r.word

  fn initial() -> u32:
    return count+as_u32(fixed[0])+bytes.len

  fn dirty() -> bool:
    count=41
    fixed[0]=13
    return bytes.fill(1024,211)
"#;

#[test]
fn live_retired_and_fresh_slots_are_distinct() {
    let mut bundle = bind(SOURCE).unwrap();
    let body = bundle
        .c_source
        .split_once("if (slot->phase == ")
        .map(|(_, create)| create)
        .unwrap()
        .split("return 0;")
        .next()
        .unwrap();
    assert!(!body.contains("LaserArena l_"));
    assert_eq!(body.matches("laser_arena_init(&slot->").count(), 2);
    assert!(!body.contains("memset(slot,"));
    assert_eq!(body.matches(".inline_buf, 0, sizeof(").count(), 2);
    assert!(body.contains("memset(&slot->f0.inline_buf, 0, sizeof(slot->f0.inline_buf))"));
    assert!(body.contains("memset(&slot->f1.inline_buf, 0, sizeof(slot->f1.inline_buf))"));
    // The empty payload is normally unobservable. Check every byte in
    // the compiled C before publication, including the unused part of a row.
    let publish = "    slot->phase = ";
    assert_eq!(bundle.c_source.matches(publish).count(), 2);
    let end = bundle.c_source.rfind(publish).unwrap();
    bundle.c_source.insert_str(
        end,
        r#"
    _Static_assert(sizeof(Row) == 16, "padded row");
    if (slot->f0.desc.elem_size != 16 || slot->f0.desc.elem_align != _Alignof(Row)
        || slot->f0.desc.drop_fn || slot->f0.data || slot->f0.len || slot->f0.cap != 64
        || slot->f0.bytes_budget != 1040 || slot->f0.bytes_used) abort();
    if (slot->f1.desc.elem_size != 1 || slot->f1.desc.elem_align != 1
        || slot->f1.desc.drop_fn || slot->f1.data || slot->f1.len || slot->f1.cap != 1024
        || slot->f1.bytes_budget || slot->f1.bytes_used) abort();
    for (size_t i=0; i<sizeof(slot->f0.inline_buf); ++i)
        if (slot->f0.inline_buf[i] || slot->f1.inline_buf[i]) abort();
"#,
    );
    // Overwrite the entire retired slot, including every byte of row
    // padding, after the last drop and before publishing retired.
    let retire = bundle.c_source.find(publish).unwrap();
    bundle
        .c_source
        .insert_str(retire, "    memset(slot, 0xa5, sizeof(*slot));\n");
    run_binding(
        bundle,
        "in-place-owner",
        r#"
use host::{Session,Error::*};
unsafe extern "C" {
    fn allocated()->i32;
    fn allocation_attempts()->i32;
    fn refuse(n:i32);
}
fn main() {
    drop(Session::new(3).unwrap());
    {
        let mut fresh=Session::new(1).unwrap();
        fresh.create(0).unwrap();
        assert_eq!(fresh.read(0,0),Err(Trap));
    }
    {
        let mut spill=Session::new(1).unwrap();
        spill.create(0).unwrap();
        for i in 0..65 {assert_eq!(spill.put(0,i),Ok(true));}
        assert_eq!(unsafe{allocated()},1);
    }
    assert_eq!(unsafe{allocated()},0);
    let mut s=Session::new(3).unwrap();
    assert_eq!(s.create(3),Err(Bounds));
    assert_eq!(s.number(0),Err(Closed));
    assert_eq!(s.read(0,0),Err(Closed));
    s.create(0).unwrap();
    s.create(1).unwrap();
    assert_eq!(s.dirty(0),Ok(true));
    assert_eq!(s.initial(1),Ok(7));
    assert_eq!(s.put(1,199),Ok(true));
    for i in 0..64 {assert_eq!(s.put(0,i+1),Ok(true));}
    assert_eq!(s.create(0),Err(Occupied));
    unsafe{refuse(1)}
    assert_eq!(s.put(0,65),Ok(false));
    assert_eq!(unsafe{allocation_attempts()},1);
    assert_eq!(s.number(0),Ok(64));
    for i in 0..64 {assert_eq!(s.read(0,i),Ok(i as u64+1));}
    unsafe{refuse(0)}
    assert_eq!(s.put(0,65),Ok(true));
    assert_eq!(s.put(0,66),Ok(false));
    assert_eq!(s.read(0,64),Ok(65));
    assert_eq!(unsafe{allocated()},1);
    s.destroy(0).unwrap();
    s.destroy(0).unwrap();
    assert_eq!(unsafe{allocated()},0);
    assert_eq!(s.number(0),Err(Closed));
    assert_eq!(s.read(0,0),Err(Closed));
    assert_eq!(s.read(1,0),Ok(199));
    s.create(0).unwrap();
    assert_eq!(s.initial(0),Ok(7));
    assert_eq!(s.number(0),Ok(0));
    s.create(2).unwrap();
    for i in 0..65 {assert_eq!(s.put(2,i),Ok(true));}
    assert_eq!(unsafe{allocated()},1);
    assert_eq!(s.read(0,0),Err(Trap));
    s.destroy(1).unwrap();
    assert_eq!(s.create(1),Err(Trap));
    s.restart();
    assert_eq!(unsafe{allocated()},0);
    s.restart();
    for i in 0..3 {
        assert_eq!(s.number(i),Err(Closed));
        s.create(i).unwrap();
        assert_eq!(s.initial(i),Ok(7));
        assert_eq!(s.number(i),Ok(0));
        assert_eq!(s.put(i,333),Ok(true));
        assert_eq!(s.read(i,0),Ok(333));
    }
}
"#,
    );
}

#[test]
fn padded_row_budget_and_fallible_construction_stay_separate() {
    let b = bind(&SOURCE.replace("1040", "1039")).unwrap();
    run_binding(
        b,
        "in-place-budget",
        r#"
unsafe extern "C"{fn allocation_attempts()->i32;}
fn main(){
    let mut s=host::Session::new(1).unwrap();
    for _ in 0..2 {
        s.create(0).unwrap();
        for i in 0..64 {assert!(s.put(0,i).unwrap());}
        assert!(!s.put(0,999).unwrap());
        assert_eq!(s.number(0),Ok(64));
        assert_eq!(s.read(0,63),Ok(63));
        assert_eq!(unsafe{allocation_attempts()},0);
        s.destroy(0).unwrap();
    }
}
"#,
    );
    let mixed = bind(RING).unwrap();
    assert!(!mixed.c_source.contains("slot->phase"));
    assert!(mixed.c_source.contains("slot->ready"));
}

#[test]
fn require_a_matching_arena_definition_before_commit() {
    let (beam, owner) = host_owner(SOURCE, "Ring").unwrap();
    let m = elaborate_source("ring", &beam);
    assert!(!m.has_errors());
    let mut duplicate = host_owner(SOURCE, "Ring").unwrap().1;
    duplicate.fields.push(duplicate.fields[0].clone());
    assert!(
        emit_owner(&m, &duplicate, EmitOptions::default())
            .err()
            .unwrap()
            .contains("duplicate")
    );
    for i in 0..8 {
        let mut bad = m.clone();
        let f = bad
            .functions
            .iter_mut()
            .find(|f| f.name.ends_with("_construct"))
            .unwrap();
        let pos = f
            .body
            .iter()
            .position(|s| matches!(s, IrStmt::ArenaNew { .. }))
            .unwrap();
        let mut def = f.body.remove(pos);
        let IrStmt::ArenaNew {
            dst,
            elem,
            budget_bytes,
            ..
        } = &mut def
        else {
            unreachable!()
        };
        match i {
            0 => {}
            1 => {
                *elem = Ty::Scalar(ScalarTy::U32);
                f.body.insert(pos, def);
            }
            2 => {
                f.body.insert(pos, def.clone());
                f.body.insert(pos, def);
            }
            3 => {
                dst.0 = 999;
                f.body.insert(pos, def);
            }
            4 => {
                let laser_ir::PureExpr::Int(n, ..) = budget_bytes else {
                    unreachable!()
                };
                *n = -1;
                f.body.insert(pos, def);
            }
            5 => {
                let laser_ir::PureExpr::Int(_, ty, _) = budget_bytes else {
                    unreachable!()
                };
                *ty = Ty::Scalar(ScalarTy::I32);
                f.body.insert(pos, def);
            }
            6 => {
                f.body.insert(pos, def);
                let drop = f
                    .body
                    .iter()
                    .find(|s| matches!(s, IrStmt::DropLocal { .. }))
                    .unwrap()
                    .clone();
                f.body.insert(f.body.len() - 1, drop);
            }
            _ => {
                f.body.insert(pos, def);
                f.body.retain(|s| !matches!(s, IrStmt::DropLocal { .. }));
            }
        }
        assert!(
            emit_owner(&bad, &owner, EmitOptions::default()).is_err(),
            "{i}"
        );
    }
}

#[test]
fn mixed_owner_checks_the_arena_element_before_emitting_cleanup() {
    let (beam, owner) = host_owner(RING, "Ring").unwrap();
    let mut m = elaborate_source("mixed", &beam);
    let f = m
        .functions
        .iter_mut()
        .find(|f| f.name.ends_with("_construct"))
        .unwrap();
    let init = f
        .body
        .iter_mut()
        .find(|s| matches!(s, IrStmt::ArenaNew { .. }))
        .unwrap();
    let IrStmt::ArenaNew { elem, .. } = init else {
        unreachable!()
    };
    *elem = Ty::Scalar(ScalarTy::U8);
    let err = emit_owner(&m, &owner, EmitOptions::default())
        .err()
        .unwrap();
    assert!(err.contains("invalid owner arena initializer"), "{err}");
}

#[test]
fn a_consistently_changed_initializer_must_still_match_the_receiver() {
    for source in [SOURCE, RING] {
        let (beam, owner) = host_owner(source, "Ring").unwrap();
        let mut m = elaborate_source("changed", &beam);
        let f = m
            .functions
            .iter_mut()
            .find(|f| f.name.ends_with("_construct"))
            .unwrap();
        let (dst, elem) = f
            .body
            .iter_mut()
            .find_map(|s| match s {
                IrStmt::ArenaNew { dst, elem, .. } => Some((*dst, elem)),
                _ => None,
            })
            .unwrap();
        *elem = Ty::Scalar(ScalarTy::U8);
        f.locals[dst.0 as usize].ty = Ty::ArenaScalar(ScalarTy::U8);
        let err = emit_owner(&m, &owner, EmitOptions::default())
            .err()
            .unwrap();
        assert!(err.contains("invalid receiver"), "{err}");
    }
}

#[test]
fn handle_arenas_reset_but_paged_owners_keep_their_own_constructor() {
    let source = r#"record Row:
  value:u32
owner Ring:
  items:Arena[Handle[Row]]=arena_new(0)
  fn number() -> u32:
    return items.len
"#;
    let handles = bind(source).unwrap();
    assert!(handles.c_source.contains("slot->f0.inline_buf"));
    run_binding(
        handles,
        "in-place-handle",
        r#"
fn main() {
    let mut s=host::Session::new(1).unwrap();
    for _ in 0..2 {
        s.create(0).unwrap();
        assert_eq!(s.number(0),Ok(0));
        s.destroy(0).unwrap();
    }
}
"#,
    );
    let source = include_str!("../../../../examples/directory.lsrk");
    let (beam, owner) = host_owner(source, "Directory").unwrap();
    let m = elaborate_source("directory", &beam);
    let paged = emit_paged_owner(&m, &owner, EmitOptions::default()).unwrap();
    assert!(!paged.c_source.contains("slot->phase"));
    assert!(paged.c_source.contains("slot->ready"));
}
