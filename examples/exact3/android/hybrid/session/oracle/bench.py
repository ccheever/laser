import os
from pathlib import Path
import subprocess

here=Path(__file__).resolve().parent
work=Path(os.environ["TMPDIR"])
stock=(Path(os.environ["RUST_TREE"])/"android/hybrid/src/core_engine.rs").read_text()
start=stock.index("    const MAX_PUMP_ROUNDS:")
body=stock[start:stock.index("\n}",start)]
pre=(here/"pump.rs").read_text().split("fn main()")[0]
pre+="#[inline(never)]\nfn stock(engine:&mut Engine,loader:&mut Loader,transport:&mut (),ibex:&mut Option<Carrier>,now_ms:u64){\n"
(work/"bench.rs").write_text(pre+body+"\n}\n"+(here/"pump_bench.rs").read_text())
subprocess.run(["rustc","--edition=2021","-O","bench.rs","-L",".","-l","static=fields"],cwd=work,check=True)
print(subprocess.check_output([work/"bench"],cwd=work,text=True),flush=True)
subprocess.run(["rustc","--edition=2021","-O",here/"store_bench.rs","-L",".","-l",
                "static=fields","-o","store_bench"],cwd=work,check=True,
                env=dict(os.environ,AH_ABI=str(work/"abi"),AH_SRC=str(here)))
print(subprocess.check_output([work/"store_bench"],cwd=work,text=True),flush=True)
