"""Use the static library built by ./check.sh build or ./check.sh bench."""
from pathlib import Path
import os
import subprocess
import sys

name = "pending" if sys.argv[1:] == ["pending"] else "names"
assert not sys.argv[1:] or name == "pending"

work=Path(os.environ["CARGO_TARGET_DIR"]).resolve()/"ibx-check"
abi=work/"replay-abi"
os.environ["K_ABI"]=str(abi/"ibx.rs")
assert os.environ["K_PIN"][:12] in (abi/"ibx.rs").read_text().splitlines()[0]
exe=work/("bench_"+name)
records=[]
for options in [["--cfg","measure_heap"],[]]:
    subprocess.run(["rustc","--edition=2024","-O","-Adead_code",*options,
                    f"oracle/bench_{name}.rs","-L",abi,"-lstatic=ibx","-o",exe],check=True)
    records.append(subprocess.check_output([exe],text=True))
data="".join(records)
print(data,end="")
(work/f"paired-{name}.txt").write_text(data)
