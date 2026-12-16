"""After the untouched suites, exercise single-line calls and capture dependency replies."""
import hashlib
import os
from pathlib import Path

folder = Path(__file__).parent
scratch = Path(os.environ["TMPDIR"])


def check(run, commands, staged, flags):
    path = staged / "text/engine/src/lines/walk.rs"
    source = path.read_text()
    anchor = "            let status ="
    assert source.count(anchor) == 1
    probe = source.replace(anchor, "            #[cfg(test)] record_reply(j, &r, line);\n"+anchor)
    probe += (folder / "transcript.rs").read_text()
    probe += """
#[test]
fn te_driver_trace() {
    let mut data=Vec::new();
    let mut emit=|row:&[u32]| {
        data.extend((row.len() as u32).to_le_bytes());
        for x in row { data.extend(x.to_le_bytes()); }
    };
""" + (folder / "driver.rs").read_text() + """
    std::fs::write(std::path::Path::new(env!("TMPDIR")).join("observed.bin"),data).unwrap();
}
"""
    try:
        path.write_text(probe)
        log = run("cargo","test","--offline","--locked","-p","exact-text","--lib","te_driver_trace",
                  cwd=staged,env=dict(os.environ,**flags))
        assert "1 passed" in log
    finally:
        path.write_text(source)
    got = (scratch/"observed.bin").read_bytes()
    assert got == (scratch/"driver.bin").read_bytes(), "line results or provider transcript changed"
    return dict(driver_sha256=hashlib.sha256(got).hexdigest())
