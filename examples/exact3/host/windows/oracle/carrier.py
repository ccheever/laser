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
        return match[1]+f'\n    crate::HITS[{i}].fetch_add(1,std::sync::atomic::Ordering::Relaxed);'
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
        log=run("cargo","build","--offline","--locked","-p","exact-windows",
            "--config","profile.dev.package.exact-windows.opt-level=2",
            "--example","platform","--message-format=json",cwd=tree)
        artifacts=[json.loads(line) for line in log.splitlines() if line.startswith("{")]
        exe, = [a["executable"] for a in artifacts if a.get("executable") and a["target"]["name"]=="platform"]
        expected=Path("oracle/platform.txt").read_text().splitlines()
        for control in (True,False):
            log=run(exe,"stock" if control else "adapter",cwd=d,reject=control)
            rows=re.findall(r"^VECTOR (.*)",log,re.M)
            assert rows==expected and rows, "window procedure vectors differ"
            count=int(re.search(r"^effects (\d+)",log,re.M)[1])
            if control:
                assert "no K return from" in log and "returned " not in log, log[-500:]
                baseline=count
        returned=re.findall(r"^returned (\w+)",log,re.M)
        assert count==baseline and returned==names
        compared=int(re.search(r"^compared (\d+)",log,re.M)[1])
        assert compared>=1_000_000
        return dict(callbacks=len(rows),effects=count,generated=compared,
                    returns=returned,stock_rejected=True)
    finally:
        manifest.write_text(original)
        shutil.rmtree(out)
