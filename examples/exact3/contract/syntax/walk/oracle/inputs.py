from pathlib import Path
import os, re
walk = (Path(os.environ["RUST_TREE"])/"contract/syntax/src/walk.rs").read_text()
cases = re.findall(r'"(component App\n[^"]+)"',walk)
assert len(cases)==2
for i,src in enumerate(cases):
    Path(f'case{i}').write_text(src)
