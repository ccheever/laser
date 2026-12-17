//! @ref LLP 0046.040.002.002#reviewed-design — compare the actual
//! generated writer, the original K validator and an independent oracle.
use super::*;

const SOURCE: &str = include_str!("../../../../examples/direct/intervals.lsrk");
const RUN: &str = r#"
use api::{CheckedView, CheckedWriter};
fn main() {
    let mut rows=vec![[0,0,0]];
    assert!(CheckedWriter::new(&mut rows).is_none());
    rows.clear();
    let mut w=CheckedWriter::new(&mut rows).unwrap();
    w.push_runs([0,3,5]).unwrap();
    assert_eq!(w.push_runs([3,7,9]),Err(api::WriterError::Full)); // full
    assert!(w.reserve_runs(2));
    assert_eq!(w.push_runs([8,8,9]),Err(api::WriterError::Invalid)); // assigns the carry before rejection
    assert_eq!(w.push_runs([2,4,9]),Err(api::WriterError::Invalid));
    w.push_runs([3,7,9]).unwrap();
    assert!(w.len_runs()==2);
    let view=w.finish().unwrap();
    assert_eq!(view.find(2), Ok(5));
    assert_eq!(view.find(3), Ok(9));
    assert_eq!(view.find(7), Ok(0));
    assert_eq!(rows,[[0,3,5],[3,7,9]]);
    for n in 0..=3 {
        for mut code in 0..16usize.pow(n) {
            let mut data=Vec::new();
            for k in 0..n {
                data.push([(code&3) as u32, ((code>>2)&3) as u32, k+1]);
                code>>=4;
            }
            let ok=data.iter().all(|[a,b,_]|a<b)
                && data.windows(2).all(|w| w[0][1]<=w[1][0]);
            let scanned=CheckedView::new(data.as_flattened()).unwrap();
            assert_eq!(scanned.is_some(),ok);
            let mut storage=Vec::with_capacity(n as usize);
            let mut w=CheckedWriter::new(&mut storage).unwrap();
            let made=if data.iter().all(|r|w.push_runs(*r).is_ok()) { w.finish() }else{ None };
            assert_eq!(made.is_some(),ok);
            if let Some(view)=made {
                for x in 0..5 {
                    let answer=data.iter().find(|[a,b,_]|*a<=x && x<*b).map_or(0, |r|r[2]);
                    assert_eq!(view.find(x),Ok(answer));
                    assert_eq!(scanned.unwrap().find(x),Ok(answer));
                }
            }
        }
    }
    let mut rows=Vec::with_capacity(1);
    let mut w=CheckedWriter::new(&mut rows).unwrap();
    assert!(!w.reserve_runs(usize::MAX));
    w.push_runs([u32::MAX-1,u32::MAX,7]).unwrap();
    assert_eq!(w.finish().unwrap().find(u32::MAX-1),Ok(7));
}
"#;

#[test]
fn derive_writer_or_reject_before_publication() {
    let dir = std::env::temp_dir().join(format!("laser-writer-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let generate = |source: &str, dest: &str, ok| {
        fs::write(dir.join("runs.lsrk"), source).unwrap();
        build(
            &dir,
            &[
                "build",
                "runs.lsrk",
                "--release",
                "--borrowed-view",
                "--checked-writer",
                "--emit-abi",
                dest,
                "--static-lib",
                &format!("{dest}/libruns.a"),
                "--json",
            ],
            ok,
        )
    };
    let log = generate(SOURCE, "first", true);
    assert!(log.contains("\"checked_writer\":true"));
    compile(&dir, "first", "first", RUN, None);
    count_scans(&dir);
    for flags in [
        vec!["--checked-writer"],
        vec!["--borrowed-view", "--checked-writer=yes"],
        vec!["--borrowed-view", "--checked-writer", "--asm"],
        vec!["--borrowed-view", "--checked-writer", "--checked-writer"],
    ] {
        let mut args = vec!["build", "runs.lsrk", "--release", "--emit-abi", "bad"];
        args.extend(flags);
        build(&dir, &args, false);
        assert!(!dir.join("bad/runs.rs").exists());
    }
    let plain = build(
        &dir,
        &[
            "build",
            "runs.lsrk",
            "--release",
            "--borrowed-view",
            "--emit-abi",
            "plain",
            "--static-lib",
            "plain/libruns.a",
            "--json",
        ],
        true,
    );
    assert!(plain.contains("\"checked_writer\":false"));
    assert!(
        !fs::read_to_string(dir.join("plain/runs.rs"))
            .unwrap()
            .contains("CheckedWriter")
    );
    compile(&dir, "first", "plain", RUN, Some("laser_view_"));
    for (op, why) in [
        ("w.c0.push([4,6,8]);", "E0616"),
        ("rows.push([0,2,4]);", "E0499"),
        ("drop(rows);", "E0505"),
        ("let other=w.finish();", "E0382"),
    ] {
        let code = format!(
            "fn main(){{let mut rows=Vec::with_capacity(4);let mut w=api::CheckedWriter::new(&mut rows).unwrap(); {op} let _=w.finish();}}"
        );
        compile(&dir, "first", "first", &code, Some(why));
    }
    compile(
        &dir,
        "first",
        "first",
        r#"fn main(){
        let mut rows=Vec::new();
        let v=api::CheckedWriter::new(&mut rows).unwrap().finish().unwrap();
        rows.push([0,2,4]);
        let _=v.find(0);
    }"#,
        Some("E0499"),
    );
    let changed = SOURCE.replace("start>=stop", "start>stop");
    generate(&changed, "new", true);
    compile(
        &dir,
        "new",
        "new",
        r#"fn main(){
        let mut rows=Vec::with_capacity(1);
        let mut w=api::CheckedWriter::new(&mut rows).unwrap();
        w.push_runs([1,1,3]).unwrap();
        assert_eq!(w.finish().unwrap().find(1),Ok(0));
    }"#,
        None,
    );
    compile(&dir, "first", "new", RUN, Some("laser_view_"));
    for (before, after, why) in [
        ("i=i+3", "i=i+2", "advance cursor"),
        ("runs.len-i>=3", "runs.len-i>=0", "stride"),
        ("runs.len-i>=3", "runs.len-i>=65", "stride"),
        ("runs[i+1]", "runs[i+3]", "within this record"),
        ("runs[i+1]", "runs[end]", "within this record"),
        ("start<end", "start+1<end", "total comparison"),
        (
            "start<end: return false",
            "start<end: return true",
            "return false",
        ),
        (
            "invariant i<=runs.len",
            "invariant i<runs.len",
            "only cursor",
        ),
        ("i=i+3", "i=i+1\n    i=i+3", "total comparison"),
        ("var i:u32=0", "var i:u32=1", "fresh zero"),
        ("end=stop", "end=i\n    i=stop", "state owned"),
    ] {
        let bad = SOURCE.replacen(before, after, 1);
        assert_ne!(bad, SOURCE);
        let msg = generate(&bad, "bad", false);
        assert!(msg.contains(why), "{before} {after} {msg}");
        assert!(!dir.join("bad/runs.rs").exists());
    }
    let mixed = include_str!("writer_mixed.lsrk");
    generate(mixed, "mixed", true);
    compile(
        &dir,
        "mixed",
        "mixed",
        r#"fn main(){
        let mut tags=Vec::with_capacity(2);
        let mut vals=Vec::with_capacity(2);
        assert!(api::CheckedWriter::new(&mut tags,&mut vals,usize::MAX).is_none());
        assert!(api::CheckedWriter::new(&mut tags,&mut vals,1).unwrap().finish().is_none());
        let mut w=api::CheckedWriter::new(&mut tags,&mut vals,2).unwrap();
        assert_eq!(w.push_values([0]),Err(api::WriterError::Invalid));
        assert_eq!(w.push_tags([255]),Err(api::WriterError::Invalid));
        w.push_values([u64::MAX]).unwrap();
        w.push_tags([3]).unwrap();
        w.push_tags([1]).unwrap();
        w.push_values([42]).unwrap();
        assert_eq!(w.push_values([42]),Err(api::WriterError::Length));
        assert_eq!(w.finish().unwrap().count(),Ok(2));
        assert_eq!(api::CheckedView::new(tags.as_flattened(),vals.as_flattened()).unwrap().unwrap().count(),Ok(2));
    }"#,
        None,
    );
    let cross = mixed.replace("if not (values[k]>0)", "if k>=i");
    assert!(generate(&cross, "bad", false).contains("another column's state"));
    let wrong = mixed.replace("while tags.len-i", "while values.len-i");
    assert!(generate(&wrong, "bad", false).contains("parameter order"));
    let requires = mixed.replacen(
        "  certify no_alloc",
        "  certify no_alloc\n  requires tags.len>0",
        1,
    );
    let msg = generate(&requires, "bad", false);
    assert!(msg.contains("no other preconditions"), "{msg}");
    fs::remove_dir_all(dir).unwrap();
}

// Count calls in a separate native build. A successful scan supplies a
// positive control after the writer and the consumer have both run.
fn count_scans(dir: &Path) {
    let signature = "static uint32_t laser_valid(LaserSliceU32 l_0, bool *out_ret) {";
    let c = fs::read_to_string(dir.join("first/runs.c")).unwrap();
    assert_eq!(c.matches(signature).count(), 1);
    let c = c.replace(signature, &format!(
        "static uint32_t calls;\nuint32_t observed(void){{return calls;}}\n{signature}\n++calls;"
    ));
    fs::create_dir(dir.join("counted")).unwrap();
    fs::write(dir.join("first/observe.c"), c).unwrap();
    for (program, args) in [
        (
            "clang",
            &[
                "-std=c11",
                "-O3",
                "-c",
                "first/observe.c",
                "-o",
                "observe.o",
            ][..],
        ),
        ("ar", &["rcs", "counted/libruns.a", "observe.o"][..]),
    ] {
        assert!(
            Command::new(program)
                .current_dir(dir)
                .args(args)
                .status()
                .unwrap()
                .success()
        );
    }
    compile(
        dir,
        "first",
        "counted",
        r#"
unsafe extern "C" {fn observed()->u32;}
fn main(){
    let mut rows=Vec::with_capacity(8);
    let mut w=api::CheckedWriter::new(&mut rows).unwrap();
    for i in 0..8 {w.push_runs([i,i+1,i]).unwrap();}
    assert_eq!(w.finish().unwrap().find(6),Ok(6));
    assert_eq!(unsafe{observed()},0);
    assert!(api::CheckedView::new(rows.as_flattened()).unwrap().is_some());
    assert_eq!(unsafe{observed()},1);
}
"#,
        None,
    );
}
