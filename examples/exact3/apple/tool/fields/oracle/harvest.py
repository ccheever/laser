"""Compile test modules beside their fixtures, adding observation points only."""
from pathlib import Path
import json,os,shutil,re

def simulator(work,rust,run,libs):
    root=work/"capture"
    d=root/"apple/tool/tests"
    (d/"simulator").mkdir(parents=True,exist_ok=True)
    for name in ("scene","apps","apple/awaited.toml","apple/fixtures.toml","apple/tool/tests/hourly","apple/tool/tests/carrier"):
        if not (root/name).exists(): (root/name).symlink_to(rust/name)
    src=rust/"apple/tool/tests"
    shutil.copyfile(src/"simulator.rs",d/"simulator.rs")
    for path in (src/"simulator").glob("*.rs"):
        text=path.read_text()
        if path.name=="fixtures.rs": text+="\n"+Path("oracle/simulator.rs").read_text()
        if path.name=="notes.rs":
            original='    compare_mode(record, expected, true)'
            assert text.count(original)==1
            text=text.replace(original,'''    let r=compare_mode(record,expected,true);
    println!("VECTOR {}",json!(["notes",record,expected,r.is_ok()]));
    r''')
        (d/"simulator"/path.name).write_text(text)
    names="exact_apple_tool exact_apple_session exact_engine_api exact_engine_slice exact_loader exact_op exact_scene png serde_json toml contract libc"
    env=dict(os.environ,CARGO_MANIFEST_DIR=str(rust/"apple/tool"))
    run(["rustc","--edition=2021","--test",d/"simulator.rs","-o","sim-capture",*libs(tuple(names.split()))],env=env)
    output=run([work/"sim-capture","--nocapture","--test-threads=1","capture_fields",
                "engine_refusals_and_presenter_failures_are_checked_independently",
                "notes_delivery_and_cancellation_mutations_are_refused"])
    assert "3 passed" in output,output[-300:]
    return "".join(line.split("VECTOR ",1)[1]+"\n" for line in output.splitlines() if "VECTOR " in line)

if __name__=="__main__":
    from check import work,rust,run,libs
    (work/"sim.jsonl").write_text(simulator(work,rust,run,libs))

def launch(work,rust,run,libs):
    tool=rust/"apple/tool"
    code=(tool/"src/simulator.rs").read_text()
    methods=[]
    for name in ("start","launch"):
        start=code.index("    pub fn "+name+"(")
        methods.append(code[start:code.index("\n    }",start)+6])
    sim=tool/"tests/simulator"
    fields=(sim/"fields.rs").read_text()
    notes=(sim/"notes.rs").read_text()
    schema=(sim/"schema.rs").read_text()
    def array(s,anchor):
        a=s.index(anchor)+len(anchor)
        return s[a:s.index(']',a)+1]
    constants=["const FIELD_SEEDS:&[(&str,&str)]=&"+array(fields,"for (seed, message) in "),
               "const STATE_SEEDS:&[&str]=&"+array(fields,"for seed in "),
               "const NOTE_SEEDS:&[&str]=&"+array(notes,"for seed in "),
               "const PAINT_SEEDS:&[(&str,&str)]=&"+array(schema,"let seeds = ")]
    (work/"launch.inc").write_text(";\n".join(constants)+";\nimpl Simulator {\n"+"\n".join(methods)+"\n}\n")
    shutil.copyfile("oracle/launch.rs",work/"launch.rs")
    run(["rustc","--edition=2021","launch.rs","-o","launch",*libs(("serde_json","exact_apple_tool"))])
    return run([work/"launch"])
