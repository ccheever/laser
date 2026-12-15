"""Portable mutation driver. The caller supplies the frozen types path."""
from pathlib import Path
import tempfile, os, subprocess, re
sources=[Path(os.environ["SES_TYPES"])]
sources.extend(map(Path,(Path("base.order").read_text()+Path("sources.order").read_text()).split()))
sources.extend(Path("oracle")/x for x in ("trace.lsrk","vectors.lsrk","private.lsrk","pool.lsrk","bulk.lsrk"))
text="".join(re.sub("^from .*\n","",f.read_text(),flags=re.M)+"\n" for f in sources)
with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as d:
    src=Path(d)/"case.lsrk"
    src.write_text(text)
    wasm=src.with_suffix(".wasm")
    subprocess.run([os.environ["LASER"],"build",src,"--release","--lean","--target=wasm32",
                    "--wasm-ld-arg","-zstack-size=1048576","-o",wasm],check=True)
    assert int(subprocess.check_output(["node","oracle/wasm.js",wasm],timeout=12))==text.count("pub fn test_")
