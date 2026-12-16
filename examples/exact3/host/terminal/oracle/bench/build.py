"""Optional optimized probes. Run from the crate after ./check.sh build."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

sys.path.insert(0,"oracle")
from adapter import adapt
from profiles import profile_source

rust=Path(os.environ["RUST_TREE"]).resolve()
build=Path(os.environ["CARGO_TARGET_DIR"]).resolve()/"terminal-check"
os.environ["TERM_BINDINGS"]=str(build/"terminal.rs")
os.environ["TMPDIR"]=str(build)
out=build/"bench"
out.mkdir(exist_ok=True)
cmd=["rustc","--edition=2021","-O","-Cpanic=abort","-Cembed-bitcode=yes",
     "-L",str(build),"-lstatic=terminal","-o",str(out/"compare")]
deps=subprocess.check_output(["cargo","build","--offline","--locked","--release",
    "--target-dir",out/"target","--jobs","1","--message-format=json","-p","unicode-width",
    "-p","unicode-segmentation"],cwd=rust,text=True)
for event in map(json.loads,deps.splitlines()):
    if event["reason"]=="compiler-artifact" and event["target"]["name"] in ("unicode_width","unicode_segmentation"):
        lib,=[p for p in event["filenames"] if p.endswith(".rlib")]
        cmd+=["--extern",event["target"]["name"]+"="+lib]

def methods(crate,adapted):
    s=(crate/"src/measure.rs").read_text()
    cols=s[s.index("pub fn cluster_cols"):s.index("/// Wrap")]
    rows=s[s.index("pub(crate) fn rows("):s.index("/// ["+chr(96)+"StyledPlatform")]
    fifo=profile_source(crate,adapted).split("#[derive(Clone,Copy,Debug)]",1)[0]
    imports=("use crate::TerminalClusters as _;" if adapted else
             "use unicode_segmentation::UnicodeSegmentation; use unicode_width::UnicodeWidthStr;")
    return imports+"\n"+cols+rows+fifo+Path("oracle/bench/workloads.inc").read_text()

with tempfile.TemporaryDirectory(dir=out) as tmp:
    original=rust/"host/terminal"
    projected=Path(tmp)/"terminal"
    shutil.copytree(original,projected)
    adapt(projected,build)
    src=Path(tmp)/"paired.rs"
    src.write_text('#[allow(dead_code)] mod k {include!(env!("TERM_BINDINGS"));}\n'
        +Path("oracle/adapter/clusters.rs").read_text()
        +"\nmod stock {\n"+methods(original,False)+"}\n"
        +"\nmod adapted {\n"+methods(projected,True)+"}\n"
        +Path("oracle/bench/compare.rs").read_text())
    subprocess.run(cmd+[src],check=True)
