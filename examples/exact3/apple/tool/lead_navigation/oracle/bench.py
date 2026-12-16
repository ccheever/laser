"""Time preflight-checked, owned Swift extraction on both release builds."""
from stock import *
import replay
import compiler_guard
import shutil
import statistics

pin=compiler_guard.identity()
replay.group=group
reference=Path(os.environ["RUST_TREE"])/"apple"
for path in [here/"bench.rs",reference/"tool/tests/navigation/applier_helpers.rs",
             reference/"swift/Applier.swift",reference/"swift/App.swift"]:
    shutil.copyfile(path,work/path.name)
(work/"forms.lsrk").write_text(replay.source())
replay.run(os.environ["LASER"],"build","forms.lsrk","--release","--lean","--static-lib","libforms.a","--emit-abi","abi")
replay.run("rustc","--edition=2021","-O","bench.rs","-L",".","-lstatic=forms","-o","bench")
output=subprocess.check_output([work/"bench"],cwd=work,text=True)
compiler_guard.verify(pin)
rows=list(csv.DictReader(output.splitlines()))
assert len(rows)==21
print(output,end="")
for key in ("k_ns","control_ns"):
    print(key,statistics.median(100*(int(r[key])/int(r["rust_ns"])-1) for r in rows))
(work/"navigation-pairs.csv").write_text(output)
