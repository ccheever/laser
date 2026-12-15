"""Record the first successful return of each tree ABI entry in each test process."""
import os
import re
from pathlib import Path

group = Path(__file__).resolve().parents[2]
code = "\n".join((group / f).read_text() for f in (group / "sources.txt").read_text().split())
expected = set(re.findall(r"^@export_abi\npub fn (cs_\w+)\(", code, re.M))
assert expected
Path("exports").write_text("\n".join(sorted(expected)) + "\n")
seen = set()

def trace(m):
    name = m[1]
    if name not in expected:
        return m[0]
    seen.add(name)
    # The 'absent' response ends the iterator even under the injected fault.
    default = "2" if name == "cs_suggestion_step" else "Default::default()"
    head, rest = m[0].split("{", 1)
    early = f"""
    if std::env::var_os("TREE_SKIP").as_deref() == Some(std::ffi::OsStr::new("{name}")) {{
        let path=std::path::PathBuf::from(std::env::var_os("TREE_TRACE").unwrap());
        std::fs::write(path.join("skipped"), b"").unwrap();
        return Ok({default});
    }}"""
    return head + "{" + early + rest + f"""
    static SEEN: std::sync::Once = std::sync::Once::new();
    SEEN.call_once(|| {{
        let dir = std::path::PathBuf::from(std::env::var_os("TREE_TRACE").unwrap());
        std::fs::write(dir.join("{name}"), b"").unwrap();
    }});"""

abi = Path(os.environ["TREE_ABI"]).read_text()
marked = re.sub(r"^pub fn (cs_\w+)\([^\n]*?\{\n(?:(?!^\}).)*?LaserError::from_status\(st\)\?;", trace, abi, flags=re.M | re.S)
assert seen == expected, expected - seen
Path("traced.rs").write_text(marked)
