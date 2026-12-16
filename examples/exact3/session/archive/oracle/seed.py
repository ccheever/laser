"""Portable mutation driver. The caller supplies the frozen types path."""
from pathlib import Path
import tempfile, os, subprocess
from assembly import join, bodies
text=join()+bodies(Path("oracle")/(name+".lsrk") for name in ("trace","vectors","private","pool","bulk"))
with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as d:
    src=Path(d)/"case.lsrk"
    src.write_text(text)
    wasm=src.with_suffix(".wasm")
    subprocess.run([os.environ["LASER"],"build",src,"--release","--lean","--target=wasm32",
                    "--wasm-ld-arg","-zstack-size=1048576","-o",wasm],check=True)
    assert int(subprocess.check_output(["node","oracle/wasm.js",wasm],timeout=12))==text.count("pub fn test_")
