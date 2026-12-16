"""Read the original input constructors and record requests before execution."""
from pathlib import Path
import hashlib
import json
import os
import re
import shutil
import subprocess

here=Path(__file__).resolve().parent
tree=Path(os.environ['RUST_TREE']).resolve()
tests=tree/"apple/tool/tests"


def between(text,first,after):
    start=text.index(first)
    return text[start:text.index(after,start)]


def stage(work):
    work.mkdir(parents=True,exist_ok=True)
    harness=(here/"harvest.rs").read_text()
    modal=(tests/"modal_dialog_animations.rs").read_text()
    anchor=(tests/"dialog_popover_anchor.rs").read_text()
    def put(key,body):
        nonlocal harness
        marker="// ORIGINAL_"+key
        assert harness.count(marker)==1
        harness=harness.replace(marker,body)
    # Collect Swift files, configuration and seed edits from the stock
    # constructors. Keep every assertion about the edited source bytes.
    build=between(modal,"const MODAL_RACES_HARNESS","struct TestSim(")
    for rel in re.findall(r'include_str!\("([^"]+)"\)',build):
        (work/rel).parent.mkdir(parents=True,exist_ok=True)
        shutil.copyfile(tests/rel,work/rel)
    shutil.copyfile(tests/"navigation/applier_helpers.rs",work/"applier_helpers.rs")
    build=build.replace("    let bundle = dir.join(", "    begin(dir,tag,module_name,defines,files);\n    let bundle = dir.join(")
    put("BUILD",build)
    # Stop at the launch boundary. Retain the unmodified argument
    # construction. Never poll for a report or manufacture UIKit results.
    launch=between(modal,"        let report_path = docs.join(record);","        let launched = launch.output()")
    assert launch.count("let _ = fs::remove_file")==2
    put("LAUNCH","\n".join(line for line in launch.splitlines() if "fs::remove_file" not in line))
    setup=between(modal,"    let swift_dir = repo_root()", "    let mut device = TestSim::acquire(")
    inputs=between(modal,"        for case in [","        // Paired W1 negative seeds")
    loops=inputs.split("        for case in [")
    assert len(loops)==3
    setup+="\n    let mut device=TestSim;\n"
    for loop in loops[1:]:
        setup+="        for case in ["+loop[:loop.index("            assert!(")]+"\n        }\n"
    setup+=between(inputs,"        let (cross_failures,", "        assert!(")
    seeds=between(modal,"        let mut seed_run =", "        assert!(")
    assert "seed_run(" in seeds and "f7e" in seeds
    seeds=seeds.replace("Result<(Vec<String>, String)>","Result<((), ())>")
    setup+=seeds
    put("MODAL",setup)
    # A symbolic SDK path keeps compiler argv comparable between machines.
    compiler=between(anchor,"fn compile_swift(","    let out = Command::new(")
    compiler=compiler[:compiler.index("    let sdk =")] + '''
    begin(out_bin.parent().unwrap(),out_bin.file_name().unwrap().to_str().unwrap(),"",&[],files);
    let sdk="@SDK".to_owned();
''' + compiler[compiler.index("    let triple ="):]
    compiler+='    println!("compile\\t{}",words(&args));\n}\n'
    compiler+=between(anchor,"const ALERT_ANCHOR_HARNESS:", "#[test]")
    put("COMPILE",compiler)
    body=between(anchor,"    let applier_src = fs::read_to_string(", "    let Some(sim) = acquire_simulator()")
    # Only inspect get_args. The command never reaches an OS process.
    spawn=between(anchor,"    let run = |path: &Path| {","            .output()")
    spawn=spawn.replace('Command::new("xcrun")','let mut cmd=Command::new("xcrun");\n        cmd')
    spawn=spawn.replace("&sim.udid",'"DIALOG-UDID"')
    body+=spawn+''';
        println!("spawn\\t{}",words(&cmd.get_args().map(|v|v.to_str().unwrap().to_string()).collect::<Vec<_>>()));
    };
'''
    names=re.findall(r'let \w+ = run\(&(\w+)\);',anchor)
    assert names==["bin","sheet_seed_bin","clip_seed_bin"]
    put("POPOVER",body+"".join("    run(&"+name+");\n" for name in names))
    assert ".output()" not in harness and "Command::new" in harness
    (work/"input.rs").write_text(harness)


def harvest(work):
    stage(work)
    env=dict(os.environ,DIALOG_ROOT=str(tree))
    subprocess.run(["rustc","--edition=2021","input.rs","-o","observe"],cwd=work,env=env,check=True)
    text=subprocess.check_output([work/"observe"],cwd=work,env=env,text=True)
    assert str(tree) not in text
    (work/"requests.tsv").write_text(text)
    return text


if __name__=="__main__":
    from collections import Counter
    work=Path(os.environ["AT_WORK"])/"harvest"
    text=harvest(work)
    print(Counter(line.split("\t")[0] for line in text.splitlines()))

