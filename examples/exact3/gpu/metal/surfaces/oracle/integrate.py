"""Run the lead's combined graph and production overlays, keeping tests intact."""
from pathlib import Path
import os, shutil, subprocess, json, re, sys, platform

group=Path.cwd()
work=Path(os.environ["TMPDIR"]).resolve()/"integration"
work.mkdir(exist_ok=True)
os.environ["GM_WORK"]=str(work)
os.chdir(group.parent)
sys.path.insert(0,str(Path("oracle").resolve()))
import join, integration

commands=[]
def run(args,log,expected_failure=False,**kwargs):
    print(log,flush=True)
    p=subprocess.run(args,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,**kwargs)
    (work/log).write_text(p.stdout)
    cmd=" ".join(map(str,args)).replace(str(work),"$GM_WORK").replace(os.environ["LASER"],"$LASER")
    commands.append(dict(command=cmd,exit=p.returncode))
    if bool(p.returncode)!=expected_failure:
        print(p.stdout[-4000:])
        raise RuntimeError(log)
    return p.stdout

def cargo(tree,*args):
    return ["cargo","test","--offline","--locked","--manifest-path",tree/"Cargo.toml","-p","exact-gpu-metal",*args]

def main():
    graph=join.joined(work,run,False)
    report=dict(commands=commands,graph=graph)
    if platform.system()=="Darwin":
        src=Path(os.environ["RUST_TREE"]).resolve()/"gpu"
        tree=work/"gpu"
        if tree.exists(): shutil.rmtree(tree)
        shutil.copytree(src,tree,ignore=shutil.ignore_patterns("target",".git"))
        integration.overlay(tree,["joined"])
        for name in ["src/window_tests.rs","src/window_change_tests.rs","tests/surface.rs","tests/pacing.rs","tests/window/cycles.rs","tests/window/host.rs"]:
            assert (src/"metal"/name).read_bytes()==(tree/"metal"/name).read_bytes()
        for pkg in ["metal","painter"]:
            args=cargo(tree,"--no-fail-fast")
            args[7]="exact-gpu-"+pkg
            output=run(args,pkg+".log")
            report[pkg]=integration.counts(output)
            if pkg=="metal":
                assert "host layer lifecycle: passed" in output
                report["surface_cases"]=re.findall(r"test ((?:window_tests::|window_change_tests::|host::)\w+) \.\.\. ok",output)
                chunk=output.split("Running tests/surface.rs")[1].split("test result:")[0]
                report["surface_cases"]+=re.findall(r"test (\w+) \.\.\. ok",chunk)
            else:
                assert "real_metal_memory_with_glyphs_blur_and_two_active_slots_stays_within_12_mib ... ok" in output
            print(pkg,report[pkg],flush=True)
    else:
        report["skipped"]=["Metal and painter require Apple"]
    (work/"report.json").write_text(json.dumps(report,indent=2)+"\n")

if __name__=="__main__": main()
