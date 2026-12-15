"""Insert probes in copies of the original rollback fixtures for the recorder.

Retain the assertions. The integrated adapter reads the untouched tests instead.
"""
from pathlib import Path
import os
src = Path("core/tests/rig/rig_fixes.rs").read_text()


def observe(name, needle, replacement):
    start = src.index("fn " + name + "(")
    body = src[start:src.index("\n}", start)+2]
    assert body.count(needle) == 1
    print(body.replace("fn " + name, "fn trace_" + name).replace(needle, replacement))


print("""
fn reason(e: &str) -> u32 {
    1+["view mismatch", "history mismatch", "future keep", "boundary mismatch"]
        .iter().position(|v|e.starts_with(v)).unwrap() as u32
}
""")
observe("wrong_keep", "let result = v.put_back(&s, kept);", """
    let result = v.put_back(&s, kept);
    print!("boundary {} {kind} {}", TAPED as u32,reason(result.unwrap_err()));
    snapshot(&s,&v); println!();
""")
observe("future_configuration", "assert_eq!(\n        v.put_back(&s, kept),", """
    let result = v.put_back(&s, kept);
    print!("future {} {mode} {}", TAPED as u32,reason(result.unwrap_err()));
    snapshot(&s,&v); println!();
    assert_eq!(result,
""")
observe("abandoned_branch_transfer", "let result = kept.transfer(&sim, &loaded);", """
    let result = kept.transfer(&sim, &loaded);
    println!("branch {} {}",TAPED as u32,reason(result.as_ref().err().unwrap()));
""")
for mode, name in enumerate(["immediate_restore", "restore_cut"]):
    call = "s.view(&mut v, &Settings::default());"
    observe(name, call, call + """
    print!("rewind {} %d",TAPED as u32);
    snapshot(&s,&v); println!();
""" % mode)
observe("restoring_an_edit_of_an_abandoned_line_cuts",
        "s.restore(&abandoned).unwrap();\n    s.view(&mut v, &Settings::default());", """
    print!("edited {}",TAPED as u32);
    snapshot(&s,&v);
    s.restore(&abandoned).unwrap();
    s.view(&mut v, &Settings::default());
    snapshot(&s,&v); println!();
""")

# These two render cases need only Chase and exact-game-core.
src = Path("core/tests/render.rs").read_text()
start = src.index("fn at(x: f32)")
with open(Path(os.environ["TMPDIR"]) / "chase.rs", "w") as out:
    print(src[start:src.index("\n}",start)+2], file=out)
    print(src[src.index("struct Chase;"):src.index("#[test]",src.index("struct Chase;"))],file=out)
    start=src.index("fn a_reader_runs_a_view_after_each_present")
    body=src[start:src.index("\n}",start)+2]
    print(body.replace("fn a_reader_runs_a_view_after_each_present_and_its_camera_follows_a_moving_entity", "pub fn follow")
          .replace("    assert_eq!(seen,", """    print!("chase {}",seen.len());
    for x in &seen { print!(" {}",x.unwrap().to_bits()); }
    println!();
    assert_eq!(seen,"""), file=out)
    start=src.index("fn a_view_keeps_the_id_its_host_gave_it()")
    body=src[start:src.index("\n}",start)+2]
    print(body.replace("fn a_view_keeps_the_id_its_host_gave_it","pub fn ids")
          .replace("    assert_eq!(seen.id()", """    println!("ids {} {} {} {}",one.id().0,other.id().0,View::default().id().0,seen.id().0);
    assert_eq!(seen.id()"""),file=out)
