import os, subprocess
from pathlib import Path
s = Path(os.environ["S"])
p = (Path(os.environ["RUST_TREE"])/"gpu/vulkan/src/pacing.rs").read_text()
src = p[p.index("#[derive(Clone, Copy, Debug)]\npub struct DisplayUpdate"):p.index("/// A Vulkan update does not bind")]
src += p[p.index("const SECOND"):p.index("const POLL_INTERVAL")]
(s/"bench.rs").write_text(Path("oracle/clock.in").read_text().splitlines()[0]+"\n"+src+Path("oracle/bench.in").read_text())
def run(*args):
    subprocess.run(args, check=True)
(s/"phase.lsrk").write_bytes(Path("clock.lsrk").read_bytes())
run(os.environ["LASER"],"build",s/"phase.lsrk","--release","--lean","--emit-abi",s/"abi","--static-lib",s/"libphase.a")
run("rustc","--edition=2024","--crate-name","bridge","--crate-type=rlib",s/"abi/phase.rs","-O","-L",f"native={s}","-lstatic=phase","-o",s/"libphase.rlib")
run("rustc","--edition=2024","-Adead_code",s/"bench.rs","--extern",f"bridge={s}/libphase.rlib","-O","-o",s/"bench")
run(s/"bench")
