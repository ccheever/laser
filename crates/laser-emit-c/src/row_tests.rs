use super::*;
use laser_ir::{RecordId, elaborate_source};
use laser_pilot::{ExecOutcome, PilotState, Val};
use std::{fs, process::Command};

// @ref LLP 0040.002#editable-records — caller storage has a natural 20-byte
// stride. Edits are visible to the next read, including a helper's edit.
const ROWS: &str = r#"record Row:
	x: u32
	y: u32
	z: u32
	a: u32
	b: u32

fn increment(edit rows: Slice[Row], i: u32) -> u32:
	var row=rows[i]
	row.x=row.x+%1
	rows[i]=row
	return row.x

@export_abi
fn twice(edit rows: Slice[Row], i: u32) -> u32:
	if rows.len==0: return 42
	let first=increment(edit rows:, i: i)
	return increment(edit rows:, i: i)

@export_abi
fn pair(edit rows: Slice[Row], others: SlabView[Row]) -> u32:
	rows[0]=others.at(0)
	rows[1]=others.at(1)
	return 0

record Large:
	tag: u8
	stamp: u64
	rate: f64

@export_abi
fn move_last(edit rows: Slice[Large], i: u32) -> u32:
	rows[i]=rows[0]
	return rows.len
"#;

#[test]
fn initialized_rows_keep_stride_and_writes() {
    let mut m = elaborate_source("rows", &laser_syntax::compact::lower(ROWS).unwrap());
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    laser_verify::verify_module(&mut m);
    let mut p = PilotState::new(&m, 100_000);
    let row = |x| {
        Val::Record(
            RecordId(0),
            vec![
                Val::Int(x),
                Val::Int(4),
                Val::Int(9),
                Val::Int(7),
                Val::Int(5),
            ],
        )
    };
    let mut args = [Val::Slice(vec![row(3), row(11)]), Val::Int(1)];
    assert_eq!(
        p.eval_fn("twice", &mut args),
        ExecOutcome::Return(Val::Int(13))
    );
    assert_eq!(args[0], Val::Slice(vec![row(3), row(13)]));
    args[1] = Val::Int(2);
    assert!(matches!(
        p.eval_fn("twice", &mut args),
        ExecOutcome::Trap(_)
    ));
    assert_eq!(
        p.eval_fn("twice", &mut [Val::Slice(vec![]), Val::Int(0)]),
        ExecOutcome::Return(Val::Int(42))
    );

    let driver = r#"
    int main(void) {
        _Static_assert(sizeof(Row)==20, "natural stride");
        _Static_assert(sizeof(Large)==24, "alignment");
        Row rows[4]={{3},{11,4,9,7,5},{15},{17}};
        LaserMutRows_Row lhs={rows,2};
        SlabView_Row rhs={rows+2,2};
        uint32_t out;
        if (laser_twice((LaserMutRows_Row){NULL,0},0,&out) || out!=42) return 1;
        if (laser_twice(lhs,1,&out) || out!=13 || rows[1].x!=13 || rows[1].b!=5 || rows[0].x!=3) return 2;
        if (laser_twice(lhs,2,&out)!=LASER_TRAP_BOUNDS || rows[2].x!=15) return 3;
        if (laser_pair(lhs,rhs,&out) || rows[0].x!=15 || rows[1].x!=17) return 4;
        rows[2].x=99;
        rhs.len=1;
        if (laser_pair(lhs,rhs,&out)!=LASER_TRAP_BOUNDS || rows[0].x!=99 || rows[1].x!=17) return 5;
        Large big[3]={{1,UINT64_MAX,0.125},{2,45,1.},{3,7,0.}};
        if (laser_move_last((LaserMutRows_Large){big,3},2,&out) || out!=3 ||
            big[2].tag!=1 || big[2].stamp!=UINT64_MAX || big[2].rate!=0.125 || big[1].tag!=2) return 6;
#ifdef CHECK_OVERLAP
        if (laser_pair(lhs,(SlabView_Row){rows+1,2},&out)!=LASER_TRAP_CONTRACT) return 7;
        if (rows[0].x!=99 || rows[1].x!=17) return 8;
        if (laser_twice(lhs,0,&rows[1].b)!=LASER_TRAP_CONTRACT) return 9;
        if (rows[0].x!=99 || rows[1].x!=17) return 10;
        if (laser_twice((LaserMutRows_Row){NULL,1},0,&out)!=LASER_TRAP_CONTRACT) return 11;
#endif
        return 0;
    }"#;
    for force in [false, true] {
        let c = emit_module(
            &m,
            EmitOptions {
                force_all_checks: force,
                ..Default::default()
            },
        )
        .c_source;
        let check = if force {
            "#define CHECK_OVERLAP 1\n"
        } else {
            ""
        };
        let path = std::env::temp_dir().join(format!("laser-editable-rows-{}-{force}", std::process::id()));
        compile_c_to_executable(
            &format!("{check}{c}{driver}"),
            &path,
            if force { "-O0" } else { "-O3" },
            force,
        )
        .unwrap();
        let status = Command::new(&path).status().unwrap();
        fs::remove_file(path).unwrap();
        assert!(status.success(), "{status:?}");
    }
    let rust = emit_rust_ffi(&m);
    assert!(rust.contains("rows: &mut [Row]"));
    assert!(rust.contains("u32::try_from(rows.len())"));
}

#[test]
fn row_edits_require_a_single_initialized_exclusive_parameter() {
    let types = "record R { v: u32 }\nrecord Q { v: u32 }\n";
    for (code, bad) in [
        ("LSR0102", "record Stored { rows: MutSlice[R] }"),
        (
            "LSR0102",
            "pub fn bad(inout s: MutSlice[R]) -> MutSlice[R] { return s }",
        ),
        (
            "LSR0105",
            "pub fn bad(inout s: MutSlice[R], in i: i64) -> u32 { let r = s.at(i)\n return r.v }",
        ),
        (
            "LSR0106",
            "pub fn bad(inout s: MutSlice[R]) -> u32 { let r = s.at(bogus: 0)\n return r.v }",
        ),
        (
            "LSR0106",
            "pub fn bad(inout s: MutSlice[R], in r: R) -> u32 { s.set(row: 0,index: r)\n return 1 }",
        ),
        (
            "LSR0106",
            "pub fn bad(inout s: MutSlice[R], inout i: u32) -> u32 { let r = s.at(inout i:)\n return r.v }",
        ),
        (
            "LSR0102",
            "pub fn bad(in s: Slice[R]) -> u32 { return s.len }",
        ),
        (
            "LSR0102",
            "pub fn bad(out s: MutSlice[R]) -> u32 { return s.len }",
        ),
        (
            "LSR1003",
            "pub fn bad(inout s: SlabView[R]) -> u32 { return s.len }",
        ),
        (
            "LSR1003",
            "record N { a: R }\npub fn bad(inout s: MutSlice[N]) -> u32 { return s.len }",
        ),
        (
            "LSR1003",
            "record X { a: bool }\npub fn bad(inout s: MutSlice[X]) -> u32 { return s.len }",
        ),
        (
            "LSR1003",
            "record A { a: Arena[u32] }\npub fn bad(inout s: MutSlice[A]) -> u32 { return s.len }",
        ),
        (
            "LSR1005",
            "pub fn bad(inout s: MutSlice[R]) -> u32 { let b = s\n return b.len }",
        ),
        (
            "LSR1010",
            "pub fn bad(inout s: MutSlice[R]) -> u32 { s = s\n return 1 }",
        ),
        (
            "LSR0106",
            "pub fn bad(inout s: MutSlice[R]) -> u32 { let b = s.at(1, 2)\n return 1 }",
        ),
        (
            "LSR0105",
            "pub fn bad(inout s: MutSlice[R], in q: Q) -> u32 { s.set(0,q)\n return 1 }",
        ),
        (
            "LSR0106",
            "pub fn bad(inout s: MutSlice[R]) -> u32 { let r = s.at(0)\n s.set(0,r,r)\n return 1 }",
        ),
        (
            "LSR1003",
            "fn two(inout a: MutSlice[R], inout b: MutSlice[R]) -> u32 { return a.len }\n\
        pub fn bad(inout s: MutSlice[R]) -> u32 { return two(inout a: s, inout b: s) }",
        ),
    ] {
        let m = elaborate_source("bad", &format!("{types}{bad}"));
        assert!(
            m.diagnostics.iter().any(|d| d.code == code),
            "{bad} {:?}",
            m.diagnostics
        );
        assert!(m.has_errors(), "{bad}");
    }
}

#[test]
fn writable_headers_are_independent_and_k_imports_stay_closed() {
    let decl = "record Dual { x: u32 }\n@export_abi\n";
    let read = elaborate_source(
        "reader",
        &format!("{decl}pub fn read(in rows: SlabView[Dual]) -> u32 {{ return rows.len }}"),
    );
    let write = elaborate_source(
        "writer",
        &format!("{decl}pub fn write(inout rows: MutSlice[Dual]) -> u32 {{ return rows.len }}"),
    );
    for m in [&read, &write] {
        assert!(!m.has_errors(), "{:?}", m.diagnostics);
        assert!(laser_ir::k_interface(m).functions.is_empty());
    }
    let reader = emit_c_header(&read);
    let writer = emit_c_header(&write);
    assert!(!reader.contains("LaserMutRows_Dual"));
    assert!(writer.contains("LaserMutRows_Dual"));
    let bad = elaborate_source(
        "other",
        "record Dual { x: f32 }\n@export_abi\npub fn other(in rows: SlabView[Dual]) -> u32 { return rows.len }",
    );
    assert!(!bad.has_errors());
    let mismatch = emit_c_header(&bad);
    for (first, second) in [(&writer, &mismatch), (&mismatch, &writer)] {
        let src = format!("{LASER_RT_H}\n{first}\n{second}\nint main(void){{return 0;}}")
            .replace("#include \"laser_rt.h\"", "");
        let path = std::env::temp_dir().join(format!("laser-dual-neg-{}", std::process::id()));
        let err = compile_c_to_executable(&src, &path, "-O3", false).unwrap_err();
        assert!(err.contains("Dual.x type"), "{err}");
    }
    for (first, second) in [(&reader, &writer), (&writer, &reader)] {
        let driver = r#"
        int main(void) {
            Dual data[2] = {{1},{2}};
            LaserMutRows_Dual edits = {data, 2};
            edits.ptr[1].x = 5;
            SlabView_Dual rows = {data, 2};
            return rows.ptr[1].x == 5 ? 0 : 1;
        }"#;
        let path = std::env::temp_dir().join(format!("laser-dual-{}", std::process::id()));
        let src = format!("{LASER_RT_H}\n{first}\n{second}\n{driver}")
            .replace("#include \"laser_rt.h\"", "");
        compile_c_to_executable(&src, &path, "-O3", false).unwrap();
        let status = Command::new(&path).status().unwrap();
        fs::remove_file(path).unwrap();
        assert!(status.success(), "{status:?}");
    }
}
