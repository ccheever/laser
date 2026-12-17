//! @ref LLP 0046.040.002.001#revised-boundary — exercise the generated
//! boundary in a separate Rust consumer, including mismatched artifacts.
use super::*;

const K: &str = include_str!("../../../../examples/direct/ordered_runs.lsrk");
const DRIVER: &str = r#"
fn main() {
    use api::CheckedView;
    assert_eq!(std::mem::size_of::<CheckedView>(), 4*std::mem::size_of::<usize>());
    assert!(!std::mem::needs_drop::<CheckedView>());
    let p=[1,3,6,11];
    let q=[2,4,10,12];
    let a=CheckedView::new(&p[..2],&p[2..]).unwrap().unwrap();
    let b=CheckedView::new(&q[..2],&q[2..]).unwrap().unwrap();
    assert!(CheckedView::new(&p[2..],&p[..2]).unwrap().is_none());
    assert!(CheckedView::new(&[1],&[2,1]).unwrap().is_none());
    assert!(CheckedView::new(&[],&[2]).unwrap().is_none());
    assert_eq!(CheckedView::new(&q[..2],&q[1..]).unwrap().unwrap().gap(), Ok(0));
    std::thread::scope(|scope| {
        let join=scope.spawn(move || a.gap().unwrap());
        assert_eq!(b.gap(),Ok(6));
        assert_eq!(join.join().unwrap(),3);
    });
    let mut short=[23];
    assert_eq!(a.endpoints(&mut short), Ok(0));
    assert_eq!(short,[23]);
    for (view, gap, ends) in [(a,3,[1,11]),(b,6,[2,12]),(a,3,[1,11])] {
        assert_eq!(view.gap(),Ok(gap));
        let mut dest=[99;2];
        assert_eq!(view.endpoints(&mut dest),Ok(2));
        assert_eq!(dest,ends);
    }
}
"#;

fn compile(dir: &Path, binding: &str, archive: &str, code: &str, error: Option<&str>) {
    fs::write(
        dir.join("probe.rs"),
        format!("mod api {{ include!(\"{binding}/runs.rs\"); }}\n{code}"),
    )
    .unwrap();
    let out = Command::new("rustc")
        .current_dir(dir)
        .args([
            "--edition=2024",
            "-O",
            "probe.rs",
            "-L",
            archive,
            "-lstatic=runs",
            "-o",
            "run",
        ])
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    if let Some(needle) = error {
        assert!(
            !out.status.success() && err.contains(needle),
            "{needle} {err}"
        );
    } else {
        assert!(out.status.success(), "{err}");
        assert!(Command::new(dir.join("run")).status().unwrap().success());
    }
}

#[test]
fn borrowed_runs_reject_mismatched_inputs_and_stale_links() {
    let dir = std::env::temp_dir().join(format!("laser-view-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let generate = |source: &str, dest: &str, ok| {
        fs::write(dir.join("runs.lsrk"), source).unwrap();
        build(
            &dir,
            &[
                "build",
                "runs.lsrk",
                "--release",
                "--json",
                "--borrowed-view",
                "--emit-abi",
                dest,
                "--static-lib",
                &format!("{dest}/libruns.a"),
            ],
            ok,
        )
    };
    let log = generate(K, "first", true);
    assert!(log.contains("\"methods\":[\"endpoints\",\"gap\"]"));
    assert!(log.contains("\"native_step_bound\":null"));
    assert!(log.contains("\"dispatch\":\"portable\""));
    let header = fs::read_to_string(dir.join("first/runs.h")).unwrap();
    assert!(!header.contains("laser_view_") && !header.contains("laser_endpoints"));
    compile(&dir, "first", "first", DRIVER, None);
    observe_calls(
        &dir,
        log.split_once("\"private_prefix\":\"")
            .unwrap()
            .1
            .split('"')
            .next()
            .unwrap(),
    );
    for incompatible in [
        "--asm",
        "--owner",
        "--prefix-output",
        "--inline-record",
        "--dev",
        "--tier1-only",
        "--borrowed-view",
        "--borrowed-view=x",
        "--target=wasm32",
    ] {
        build(
            &dir,
            &[
                "build",
                "runs.lsrk",
                "--release",
                "--borrowed-view",
                "--emit-abi",
                "bad",
                incompatible,
            ],
            false,
        );
        assert!(!dir.join("bad/runs.rs").exists());
    }
    let naked = K.replace(
        "  validated ordered(left:a,right:b)\n  facets no_gc, fuel\n  return gap(",
        "  facets no_gc, fuel\n  return gap(",
    );
    assert!(generate(&naked, "bad", false).contains("LSR0121"));
    assert!(
        generate(&K.replace("  certify no_alloc\n", ""), "bad", false).contains("certify no_alloc")
    );
    // The marked methods do not need a reachable caller. An unsupported
    // result claim there must still prevent publication.
    let lie = K.replace(
        "  return b[0]-a[a.len-1]",
        "  ensures result==12\n  return b[0]-a[a.len-1]",
    );
    let message = generate(&lie, "bad", false);
    assert!(message.contains("gap: ensures #1 is Unproved"), "{message}");
    for (body, reason) in [
        ("a.push(4);", "E0502"),
        ("drop(b);", "E0505"),
        ("view.v0=&b;", "E0616"),
        ("let _=view.endpoints(&mut a);", "E0502"),
        ("let _=view.private_gap();", "E0599"),
        ("let _=api::CheckedView { v0:&a, v1:&b };", "E0451"),
    ] {
        let src = format!(
            "fn main() {{ let mut a=vec![1,2]; let b=vec![3,4]; let mut view=api::CheckedView::new(&a,&b).unwrap().unwrap(); {body} let _=view.gap(); }}"
        );
        compile(&dir, "first", "first", &src, Some(reason));
    }
    generate(&K.replace("<=right[0]", "<right[0]"), "other", true);
    compile(&dir, "first", "other", DRIVER, Some("laser_view_"));
    generate(
        &K.replace(
            "  if left.len==0 or right.len==0:",
            "  if left.len==0: return left[0]==0\n  if right.len==0:",
        ),
        "trap",
        true,
    );
    compile(
        &dir,
        "trap",
        "trap",
        r#"fn main(){
        assert!(matches!(api::CheckedView::new(&[],&[4]), Err(api::LaserError::BoundsTrap)));
    }"#,
        None,
    );
    let other = format!(
        "{K}\n{}",
        K.split_once("@view_method")
            .unwrap()
            .0
            .replace("fn ordered(", "fn other(")
    )
    .replace("validated ordered(left:low", "validated other(left:low");
    for (bad,why) in [
        (other, "same validator"),
        (String::from("fn ordered(left,right:u32)->bool:
  facets no_gc, fuel
  certify no_alloc
  return left<=right
@view_method
fn diff(a,b:u32)->u32:
  validated ordered(left:a,right:b)
  facets no_gc, fuel
  certify no_alloc
  return b-a
"), "immutable slice parameters"),
        (K.replace("@view_method\n",""),"at least one @view_method"),
        (K.replace("left:low,right:high","left:low,right:low"),"distinct"),
        (K.replace("  validated ordered(left:low,right:high)","  validated ordered(left:low,right:high)\n  validated ordered(left:high,right:low)"),"exactly one"),
        (K.replace("fn gap(", "fn new(").replace("return gap(", "return new("),"reserved Rust view name"),
    ] {
        let msg=generate(&bad,"bad",false);
        assert!(msg.contains(why),"{msg}");
        assert!(!dir.join("bad/libruns.a").exists());
    }
    fs::remove_dir_all(dir).unwrap();
}

// Instrument a separate translation unit after generation. Neither
// the shipping bindings nor the timed links contain this counter.
fn observe_calls(dir: &Path, prefix: &str) {
    let c = fs::read_to_string(dir.join("first/runs.c")).unwrap();
    let signature =
        "static uint32_t laser_ordered(LaserSliceU32 l_0, LaserSliceU32 l_1, bool *out_ret) {";
    assert_eq!(c.matches(signature).count(), 1);
    let c = c.replace(
        signature,
        &format!("static unsigned validations;\n{signature}\n++validations;"),
    );
    let test = r#"
#include <assert.h>
int main(void) {
    uint32_t xs[]={1,3,6,11}, values[]={0,0}, result=99;
    LaserSliceU32 a={xs,2}, b={xs+2,2};
    uint8_t ok=3;
    assert(!@entry0(a,b,&ok) && ok==1 && validations==1);
    for (int i=0; i<5; ++i) {
        assert(!@entry2(a,b,&result) && result==3);
        assert(!@entry1(b,(LaserMutSliceU32){values,2},a,&result));
        assert(result==2 && values[0]==1 && values[1]==11);
    }
    assert(@entry1(b,(LaserMutSliceU32){xs+1,2},a,&result)==LASER_TRAP_CONTRACT);
    assert(@entry2(a,b,xs+2)==LASER_TRAP_CONTRACT);
    assert(validations==1 && xs[1]==3 && xs[2]==6);
    assert(!@entry0(b,a,&ok) && ok==0 && validations==2);
}
"#
    .replace('@', prefix);
    fs::write(dir.join("counter.c"), c + &test).unwrap();
    assert!(
        Command::new("clang")
            .current_dir(dir)
            .args(["-std=c11", "-O3", "counter.c", "-o", "counter"])
            .status()
            .unwrap()
            .success()
    );
    assert!(
        Command::new(dir.join("counter"))
            .status()
            .unwrap()
            .success()
    );
}

#[path = "writer.rs"]
mod writer;
