import os
from pathlib import Path
import platform
import subprocess

def measure(cargo,crate,tmp):
    os.environ["TUI_ABI"] = str(tmp/"tui.rs")
    os.environ["TUI_RING"] = str(Path("oracle/adapter/ring.rs").resolve())
    (crate/"examples/bench.rs").write_text(Path("oracle/bench.rs").read_text())
    cargo("rustc","--config","profile.dev.package.exact-tui-stub.opt-level=3",
          "--example","bench","--","-Copt-level=3","-L",tmp,"-lstatic=tui")
    exe = Path(os.environ["CARGO_TARGET_DIR"])/"debug/examples/bench"
    print("sample,arm,elapsed_ns,max_rss_bytes,checksum")
    check = None
    samples = []
    for i in range(9):
        arms = ["rust","control","k"]
        for arm in arms[i%3:]+arms[:i%3]:
            child = subprocess.Popen([exe,arm],stdout=subprocess.PIPE,text=True)
            _,status,usage = os.wait4(child.pid,0)
            child.returncode = os.waitstatus_to_exitcode(status)
            assert not child.returncode
            ns,value = map(int,child.stdout.read().split())
            if check is None:
                check=value
            assert value==check
            rss = usage.ru_maxrss*(1024 if platform.system()=="Linux" else 1)
            line = f"{i},{arm},{ns},{rss},{value}"
            print(line)
            samples.append(line)
    Path("bench.csv").write_text("sample,arm,elapsed_ns,max_rss_bytes,checksum\n"+"\n".join(samples)+"\n")
