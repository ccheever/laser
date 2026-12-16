"""Measure stream digests after archive/check.sh or callback decisions after ../check.sh build."""
import csv
import os
from pathlib import Path
import platform
import subprocess
import sys


def measure(work):
    driver=work/"measure.rs"
    exe=work/"measure"
    original=(work/"reference.rs").read_text().replace("fn main()", "fn unused_main()")
    driver.write_text(original+Path(__file__).with_name("measure.rs").read_text())
    subprocess.run(["rustc","--edition=2024","-O","-Awarnings",driver,"-L",work,
                    "-lstatic=candidate","-o",exe],check=True)
    samples(work,exe,["calls","input_bytes","digest"])


def callbacks(work,noise):
    import shutil
    root=Path(__file__).resolve().parents[2]
    sys.path.insert(0,str(root/"oracle"))
    from overlay import overlay

    trial=work/"callback-bench"
    src=trial/"metal/src"
    src.mkdir(parents=True,exist_ok=True)
    path=src/"archive.rs"
    shutil.copyfile(Path(os.environ["RUST_TREE"],"gpu/metal/src/archive.rs"),path)
    stock=path.read_text()
    overlay(trial)
    joined=path.read_text()

    def paths(name, code, start_open, start_save):
        a=code.index(start_open)
        b=code.index("    let origin = Origin {",a)
        c=code.index(start_save)
        d=code.index("    let data = fs::read(payload)",c)
        return f"""
fn {name}_open(opened: Opened) -> Result<Option<u64>, String> {{
    let staged = ();
    let open_cached = |_: &()| opened;
{code[a:b]}
    Ok(Some(raw))
}}
fn {name}_save(raw: u8) -> Result<(), Unsaved> {{
    let scratch = (Stage(raw),);
    let url = ();
    let failed = |text: String| Unsaved::Failed(text);
{code[c:d]}
    Ok(())
}}
"""
    bodies=paths("stock",stock,'    let Some(raw) = ffi::native("open cached archive"', "    if let Err(error) = serialize(raw, &url)")
    bodies+=paths("joined",joined,'    let opened = ffi::native("open cached archive"', "    let report = serialize(raw, &url)")
    template=Path(__file__).with_name("callback_bench.rs").read_text()
    errors=stock[stock.index("enum Unsaved {"):stock.index("impl Unsaved {")]
    adapter=Path("archive/oracle/adapter/callbacks.rs").read_text()
    driver=trial/"callbacks.rs"
    driver.write_text(template.replace("// UNSAVED",errors).replace("// ADAPTER",adapter).replace("// PATHS",bodies))
    exe=trial/"callbacks"
    subprocess.run(["rustc","--edition=2024","-O","-Awarnings",driver,"-L",work,
                    "-lstatic=gm_joined","-o",exe],env=dict(os.environ,GM_WORK=str(work)),check=True)
    # Only the literal argument K uses the candidate. Both noise labels
    # select the same pinned Rust path in the same executable.
    labels=["Rust-A","Rust-B"] if noise else ["Rust","K"]
    samples(trial,exe,["opens","saves","checksum"],labels)


def samples(work,exe,fields,labels=("Rust","K")):
    writer=csv.writer(sys.stdout,lineterminator="\n")
    writer.writerow(["pair","language",*fields,"elapsed_ns","peak_rss_bytes"])
    reference=None
    for pair in range(8):
        for language in (labels if pair%2==0 else labels[::-1]):
            with (work/"sample.txt").open("w+") as log:
                child=subprocess.Popen([exe,language],stdout=log)
                _,status,usage=os.wait4(child.pid,0)
                child.returncode=os.waitstatus_to_exitcode(status)
                if child.returncode: raise SystemExit(child.returncode)
                log.seek(0)
                calls,size,digest,elapsed=log.read().split()
            if reference is None: reference=(calls,size,digest)
            assert reference==(calls,size,digest)
            rss=usage.ru_maxrss*(1 if platform.system()=="Darwin" else 1024)
            if pair: writer.writerow([pair,language,calls,size,digest,elapsed,rss])


if __name__=="__main__":
    target=Path(os.environ["CARGO_TARGET_DIR"]).resolve()
    if sys.argv[1:] in (["callbacks"],["callback-noise"]):
        callbacks(target/"metal_reports",sys.argv[1]=="callback-noise")
    elif len(sys.argv)==1:
        measure(target/"metal_archive")
    else:
        sys.exit("expected no argument, callbacks or callback-noise")
