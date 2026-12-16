import os
from pathlib import Path
import subprocess as sp

s=Path(os.environ["S"])/"bench"
s.mkdir(exist_ok=True)
rust=Path(os.environ["RUST_TREE"])/"gpu/vulkan/src/present.rs"
body=rust.read_text()
acquire=body[body.index("    fn acquire("):body.index("    fn touched(")]
(s/"main.rs").write_text(Path("oracle/bench.in").read_text()+"\nimpl Swapchain {\n"+acquire+"}\n")
sp.run([os.environ["LASER"],"build","present.lsrk","--release","--lean","--static-lib",s/"libbench.a","--emit-abi",s],check=True)
sp.run(["rustc","--edition=2024","--crate-type=rlib","--crate-name","bridge","-O",s/"present.rs","-L",f"native={s}","-lstatic=bench","-o",s/"libbridge.rlib"],check=True)
sp.run(["rustc","--edition=2024","-O",s/"main.rs","--extern",f"bridge={s}/libbridge.rlib","-o",s/"bench"],check=True)
sp.run([s/"bench"],check=True)
