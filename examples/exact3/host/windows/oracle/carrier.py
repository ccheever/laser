"""Run the pinned win32.rs through windows-sys against scripted system calls."""
import json
import os
from pathlib import Path
import re
import shutil


def instrument(source):
    # Only the example's copy of the generated Rust bindings gets observers.
    names = []
    def mark(match):
        if match[2] not in ("event","window","engine","paint","frame","unwind","fault","time","wait"):
            return match[1]
        i=len(names)
        names.append(match[2])
        # Alter the reply after a successful call, never the Rust adapter.
        edits = {
            "event": "if prev==0 && msg==16 {out_ret=17;}",
            "window": "if prev==0 {out_ret=0;}",
            "paint": "if prev==0 {out_ret=6;}",
            "fault": "dst[0]=b'!';",
            "time": "out_ret=11.0;",
            "wait": "out_ret=12.0;",
            "engine": "if prev==3 {out_ret=0;}",
            "frame": "if prev==2 {out_ret=3;}",
            "unwind": "out_ret=15;",
        }
        hit=f'crate::HITS[{i}].fetch_add(1,std::sync::atomic::Ordering::Relaxed);'
        edit=f'if crate::changed("{match[2]}") {{ {edits[match[2]]} }}'
        return match[1]+"\n    "+hit+"\n    "+edit
    source=re.sub(r"(let st = unsafe \{ laser_win_(\w+)\(.*?\n    LaserError::from_status\(st\)\?;)",mark,source)
    assert len(set(names))==len(names)==9
    source+=f'\nconst SYMBOLS:[&str;{len(names)}]={json.dumps(names)};\n'
    source+='static HITS:[std::sync::atomic::AtomicU32; SYMBOLS.len()]=[const {std::sync::atomic::AtomicU32::new(0)}; SYMBOLS.len()];\n'
    return source,names


def compare(window,tree,d,run):
    # The pinned windows-sys declarations also build on Linux and macOS.
    # Expose that dependency to the scratch example on the current host.
    manifest=window/"Cargo.toml"
    original=manifest.read_text()
    out=window/"examples/platform"
    out.mkdir(parents=True)
    try:
        manifest.write_text(original.replace("[target.'cfg(windows)'.dependencies]",""))
        shutil.copy("oracle/adapter/build.rs",window)
        shutil.copy(d/"tally.plan",out)
        shutil.copy("oracle/mock.rs",out)
        shutil.copy(window/"src/keys.txt",out)
        shutil.copy("oracle/platform.rs",out/"main.rs")
        bindings,names=instrument((d/"win.rs").read_text())
        (out/"win.rs").write_text(bindings)
        access=Path("oracle/access.rs").read_text()
        stock=(Path(os.environ["RUST_TREE"])/"host/windows/src/win32.rs").read_text()
        # Copy the two original clock expressions for inputs outside the
        # range that Instant and Duration can represent on a live thread.
        delay=re.search(r"Duration::from_secs_f64\((.*)\);",stock)[1].replace("now()","now")
        elapsed=re.search(r"start.elapsed\(\).as_secs_f64\(\)(.*);",stock)[1]
        (out/"stock.rs").write_text(stock+access+
            f"pub(super) fn delay(at:f64,now:f64)->f64{{{delay}}}\n"
            f"pub(super) fn millis(s:f64)->f64{{s{elapsed}}}\n")
        (out/"port.rs").write_text((window/"src/win32.rs").read_text()+access+
            "pub(super) fn delay(a:f64,b:f64)->f64{wait_seconds(a,b)}\n"
            "pub(super) fn millis(s:f64)->f64{milliseconds(s)}\n")
        profiles={}
        for checked in (False,True):
            # The procedure consumes the exact Cargo setting. Deliberately
            # invert debug assertions so they cannot stand in for it.
            setting=str(checked).lower()
            (out/"overflow.rs").write_text(setting+"\n")
            profile="profile.dev.package.exact-windows."
            log=run("cargo","build","--offline","--locked","-p","exact-windows",
                "--config",profile+"opt-level=2",
                "--config",profile+"overflow-checks="+setting,
                "--config",profile+"debug-assertions="+str(not checked).lower(),
                "--example","platform","--message-format=json",cwd=tree)
            artifacts=[json.loads(line) for line in log.splitlines() if line.startswith("{")]
            exe, = [a["executable"] for a in artifacts if a.get("executable") and a["target"]["name"]=="platform"]
            log=run(exe,"dpi",cwd=d)
            profiles[setting]=len(re.findall("^rectangle ",log,re.M))
            assert profiles[setting]>=4
        shutil.copy(out/"overflow.rs",window/"src")
        expected=Path("oracle/platform.txt").read_text().splitlines()
        for control in (True,False):
            mode="stock" if control else "adapter"
            log=run(exe,mode,cwd=d,expected=int(control),capture=d/("platform-"+mode+".log"))
            rows=re.findall(r"^VECTOR (.*)",log,re.M)
            assert rows==expected and rows, "window procedure vectors differ"
            effects=re.findall(r"^effects (\d+)",log,re.M)
            assert len(effects)==1, log[-1200:]
            count=int(effects[0])
            if control:
                assert "no K return from" in log and "returned " not in log, log[-500:]
                baseline=count
        returned=re.findall(r"^returned (\w+)",log,re.M)
        assert count==baseline and returned==names
        compared=int(re.search(r"^compared (\d+)",log,re.M)[1])
        assert compared>=1_000_000
        refused=[]
        for name in names:
            for mode in ("alter","discard"):
                log=run(exe,mode,name,cwd=d,expected=int(mode=="discard"))
                assert f"{mode} {name} observed" in log, log
            refused.append(name)
        return dict(overflow_checks=profiles,discard_refused=refused,callbacks=len(rows),effects=count,generated=compared,
                    returns=returned,stock_rejected=True)
    finally:
        manifest.write_text(original)
        shutil.rmtree(out)
