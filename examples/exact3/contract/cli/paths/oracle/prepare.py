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

adapter = (Path(__file__).parent / 'adapter/root.rs').read_text()
sim = adapter
for original, mock in [
    ('std::env::var_os', 'crate::host::var_os'),
    ('std::env::current_exe', 'crate::host::current_exe'),
    ('std::fs::canonicalize', 'crate::host::canonicalize'),
    ('Path::new(OsStr::from_bytes(bytes)).is_file()', 'crate::host::probe(Path::new(OsStr::from_bytes(bytes)).into())'),
    ('ROOT.set(', 'crate::host::publish('),
]:
    assert original in sim
    sim = sim.replace(original, mock)
Path('sim.rs').write_text(sim)
Path('real.rs').write_text(adapter)
for entry, default in [('find_for_executable','Ok(())'), ('sdk_root','Path::new("")')]:
    pos = adapter.index('{',adapter.index('fn '+entry+'('))+1
    adapter = adapter[:pos]+'if crate::skip("'+entry+'"){return '+default+';}'+adapter[pos:]
Path('fault.rs').write_text(adapter)
