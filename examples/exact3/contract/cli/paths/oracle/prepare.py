"""Supply scripted host completions to a scratch copy of the Rust oracle."""
import os
from pathlib import Path

src = Path(os.environ["RUST_TREE"]) / "contract/cli/src"
code = (src / "root.rs").read_text()
# Keep std::path::absolute, all ancestor logic and all refusal formatting.
# Substitute the two environment reads, executable, canonicalization, stat
# and one-shot publication for the deterministic request recorder.
for original, mock in [
    ('std::env::', 'crate::host::'),
    ('std::fs::canonicalize', 'crate::host::canonicalize'),
    ('dir.join("contract/cli/Cargo.toml").is_file()', 'crate::host::probe(dir.join("contract/cli/Cargo.toml"))'),
    ('ROOT.set(found)', 'crate::host::publish(found)'),
]:
    assert original in code
    code = code.replace(original, mock)
Path('reference.rs').write_text(code)
