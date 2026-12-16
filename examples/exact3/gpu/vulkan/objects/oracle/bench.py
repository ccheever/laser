import os
import platform
import subprocess
from pathlib import Path

s = Path(os.environ["S"])/"benchmark"
s.mkdir(exist_ok=True)
laser = os.environ["LASER"]
(s/"unit.lsrk").write_bytes(Path("hash.lsrk").read_bytes())
subprocess.run([laser,"build",s/"unit.lsrk","--release","--lean","--emit-abi",s/"abi",
                "--static-lib",s/"libunit.a"],check=True,stdout=subprocess.DEVNULL)
src = (Path(os.environ["RUST_TREE"])/"gpu/vulkan/src/resources.rs").read_text()
hasher = src[src.index("#[derive(Default)]\npub(super) struct FxHasher"):src.index("pub(super) type FxMap")]
(s/"bench.rs").write_text(Path("oracle/bench.rs").read_text()+"\nmod reference {\nuse super::*;\n"+
                          hasher.replace("FxHasher(u64)", "FxHasher(pub u64)")+"}\nuse reference::FxHasher;")
subprocess.run(["rustc","--edition=2024","-O",s/"bench.rs","-L",s,"-lstatic=unit","-o",s/"bench"],check=True)
print("pair,language,calls,checksum,ns,peak_rss_bytes")
expected = None
for i in range(8):
    for lang in (["Rust","K"] if i%2 else ["K","Rust"]):
        with (s/"sample").open("w+") as output:
            proc = subprocess.Popen([s/"bench",lang],stdout=output)
            _,status,usage = os.wait4(proc.pid,0)
            proc.returncode = os.waitstatus_to_exitcode(status)
            assert not proc.returncode
            output.seek(0)
            calls, checksum, elapsed = map(int,output.read().split())
        expected = expected or (calls,checksum)
        assert expected == (calls,checksum)
        rss = usage.ru_maxrss*(1 if platform.system()=="Darwin" else 1024)
        if i: print(i,lang,calls,checksum,elapsed,rss,sep=",")
