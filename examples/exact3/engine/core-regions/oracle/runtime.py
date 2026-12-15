"""Observe completed calls across the generated ABI in the disposable test build."""
import os
from pathlib import Path
import re


def instrument(abi):
    # Only the copy linked into the test adapter gets probes. The original
    # Rust tests, the generated native archive and release bench stay intact.
    source = (abi / "regions.rs").read_text()
    seen = set()

    def trace(match):
        prefix, name = match.groups()
        assert name not in seen
        seen.add(name)
        return prefix + """
    static SEEN: std::sync::Once = std::sync::Once::new();
    SEEN.call_once(|| {
        let root = std::path::PathBuf::from(std::env::var_os("REGIONS_HITS").unwrap());
        std::fs::write(root.join("NAME"), []).unwrap();
    });""".replace("NAME", name)

    code = re.sub(r"(?ms)^(pub fn (cr_\w+)\([^\n]*?\{\n(?:(?!^}).)*?LaserError::from_status\(st\)\?;)", trace, source)
    exports = set(re.findall(r"(?m)^pub fn (cr_\w+)\(", source))
    assert seen == exports and seen
    path = abi / "observed.rs"
    path.write_text(code)
    return path, exports


def begin(ws, stage):
    root = ws.parent / "hits" / stage
    root.mkdir(parents=True)
    os.environ["REGIONS_HITS"] = str(root)
    return root


def record(section, path):
    names = sorted(p.name for p in path.iterdir())
    assert names, f"{path.name} did not complete a K call"
    section.setdefault("completed_calls", {})[path.name] = names


def summarize(section, exports):
    seen = set().union(*section["completed_calls"].values())
    assert seen <= exports
    section["observed_exports"] = len(seen)
    section["unobserved_exports"] = sorted(exports - seen)
