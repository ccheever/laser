"""Route native lengths to K before the generated u32 slice conversions.

Keep the generated checked conversions intact. The public Rust calls
expose the same refusal sentinels as malformed OpenType input.
"""
from pathlib import Path
import re

path = Path("ct.rs")
binding = path.read_text()
for name, tables, refusal in [
    ("ct_analyze", (None, "kern", "gpos", "gsub"), "false"),
    ("ct_face_finish", ("cmap", "kern", "gpos", "gsub"), "false"),
    ("ct_gid", ("d", None, None, None), "65536"),
    ("ct_ascii", ("d", None, None, None), "false"),
]:
    lengths = ", ".join(f"{t}.len() as u64" if t else "0" for t in tables)
    guard = f"    if !ct_table_lengths({lengths})? {{ return Ok({refusal}); }}\n"
    binding, n = re.subn(rf"(?m)^pub fn {name}\([^\n]*\{{\n",
                         lambda m: m[0] + guard, binding)
    assert n == 1, name
path.write_text(binding)
