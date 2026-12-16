"""Fast mutation probe. Run all committed cases from this copy under Node."""
from pathlib import Path
import os, re, subprocess, tempfile

def join():
    files = sorted(Path("vendor").rglob("*.lsrk")) + sorted(Path(".").glob("*.lsrk"))
    return "\n".join(re.sub(r"(?m)^from .*\n", "", p.read_text()).replace("pub record ", "record ") for p in files)

def cases():
    replay = Path("oracle/replay.lsrk")
    data = Path("oracle/vectors.txt").read_text()
    if replay.exists() and "painted_check" not in data:
        data = replay.read_text() + "\n" + data
    return data + "\n" + Path("oracle/private.lsrk").read_text() + "\n" + Path("oracle/guards.lsrk").read_text()

if __name__ == "__main__":
    with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as folder:
        src = Path(folder)/"replay.lsrk"
        wasm = src.with_suffix(".wasm")
        tests = cases()
        src.write_text(join()+"\n"+tests)
        subprocess.run([os.environ["LASER"],"build",str(src),"--target=wasm32","--wasm-ld-arg","-zstack-size=1048576","-o",str(wasm)],check=True)
        # A seeded missing malformed-field return can leave the iterator
        # at the same byte forever. Bound execution separately from compilation.
        output = subprocess.check_output(["node","oracle/wasm.js",str(wasm)],text=True,timeout=60)
        assert int(output.split()[-1]) == tests.count("pub fn test_") > 0
        print(output.strip())
