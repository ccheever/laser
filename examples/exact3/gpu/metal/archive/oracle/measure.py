"""Run after archive/check.sh. Compare the pinned Rust and K message digests."""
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
    writer=csv.writer(sys.stdout,lineterminator="\n")
    writer.writerow(["pair","language","calls","input_bytes","digest","elapsed_ns","peak_rss_bytes"])
    reference=None
    for pair in range(8):
        for language in (["Rust","K"] if pair%2==0 else ["K","Rust"]):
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
    measure(Path(os.environ["CARGO_TARGET_DIR"]).resolve()/"metal_archive")
