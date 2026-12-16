"""Run focused Rust differentials or the full generated and substitution controls."""
import os,sys,json,shutil,re,runpy
from pathlib import Path
sys.path.insert(0,str(Path("../oracle").resolve()))
filters=sys.argv[1:]
sys.argv[1:]=[]
import group as g
import extra
from extra import work

def compile_probes():
    target=work/"probes"
    if target.exists():shutil.rmtree(target)
    target.mkdir()
    # The original GPU library and its ABI dependencies come from the locked build.
    crate=target/"vulkan"
    shutil.copytree(g.rust/"gpu/vulkan",crate)
    home=Path.cwd()
    try:
        os.chdir(extra.local)
        mods=runpy.run_path("oracle/stage.py",init_globals={"Path":Path})["stage"](crate)
    finally:
        os.chdir(home)
    mods+=runpy.run_path("oracle/stage.py",init_globals={"Path":Path})["stage"](crate)
    # Both driver configurations call the same check_pixels_and_retirement.
    # Preserve the test's format, dimensions, invalid frame and all three
    # readback commands. Device creation and pixel checks stay in Cargo.
    fixture=(crate/"src/ffi/borrowed/tests.rs").read_text()
    def part(a,b):
        i=fixture.index(a)
        return fixture[i:fixture.index(b,i)]
    (crate/"src/readback.rs").write_text("{\n"+part("    let format =","    let image = cx")
        +part("    let mut invalid =","    // SAFETY:")
        +"cmd.submit(&image,format,size,&invalid);cmd.submit(&image,format,size,&source());\n"
        +part("    let color =","    cx.end(cmd)")+"}\n")
    for template in Path("oracle/generated").glob("*.in"):
        with (crate/"src"/("gv_"+template.stem+".rs")).open("a") as out:
            out.write("\n"+template.read_text())
    # Count the actual native call in the generated binding, independently
    # of the expected words returned by each adapter replacement.
    binding=(work/"abi/unit.rs").read_text()
    binding=re.sub(r"(    let st = unsafe \{ laser_(gv_\w+)\(.*?;\n)",r'\1    crate::witness("\2");\n',binding)
    (target/"witness.rs").write_text(binding)
    main=crate/"tests/probes.rs"
    main.write_text(Path("oracle/probes.rs").read_text()+mods)
    paths=set()
    deps={}
    for line in (work/"cargo.log").read_text().splitlines():
        if '"compiler-artifact"' not in line:continue
        row=json.loads(line)
        for f in row["filenames"]:
            if f.endswith(".rlib"):
                paths.add(Path(f).parent)
                deps[row["target"]["name"]]=f
    exe=target/"probes"
    args=["rustc","--edition=2024","--test",main,"-Awarnings","-Copt-level=2","-L",f"native={work}","-lstatic=unit","-o",exe]
    for name in ("ash","exact_gpu_device"):
        args.extend(["--extern",name+"="+deps[name]])
    args.extend("-Ldependency="+str(p) for p in sorted(paths))
    g.run(args,"probes-build")
    return exe

def check(entries,focus=()):
    exe=compile_probes()
    args=[exe,"--test-threads=1","--nocapture"]
    capture=work/"probes"/"fixed"
    if focus:
        print(g.run([*args,*focus],"probe-small",env={"GV_SMALL":"1","GV_FIXED":str(capture)}))
        return
    log=g.run(args,"probe-all")
    assert re.findall(r"readback input (\S+)",log)==["default","runtime-fences"]
    counts={name:int(n) for name,n in re.findall(r"generated (\w+) (\d+)",log)}
    required=set("classify zero viewport frame image upload session scopes draws transfers graphics barriers views recording result_text targets handoff minimums legacy compute".split())
    assert set(counts)==required and all(n>=1_000_000 for n in counts.values()),counts
    observed=set(re.findall(r"witness (gv_\w+)",log))
    assert observed==set(entries),(observed,set(entries))
    refused=[]
    for entry in sorted(observed):
        log=g.run([*args,"--skip","generated_"],"rust-answer-"+entry,(101,),{"GV_RUST_ANSWER":entry})
        diagnostics=(g.S/("rust-answer-"+entry+".log")).read_text()
        assert "missed native call "+entry in diagnostics and "test result: FAILED" in log,entry
        refused.append(entry)
    print("Generated",counts,"Rust substitutions refused",len(refused),flush=True)
    return dict(counts=counts,refused=refused)

if __name__=="__main__":
    if not filters:raise SystemExit("give one or more Rust test filters")
    entries=extra.prepare({},"test")
    check(entries,filters)
