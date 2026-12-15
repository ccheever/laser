import re
from pathlib import Path
import shutil

files=['number_rows','dataset_format','expr_script','disposition','expr_print']

def join(work):
    for src in Path('vendor/base/006').glob('*.lsrk'):
        assert src.read_bytes()==(Path('../../base/snapshot/006')/src.name).read_bytes()
        shutil.copyfile(src,work/src.name)
    shutil.copyfile('../types.lsrk',work/'types.lsrk')
    parts=['from "types.lsrk" import WebSpan','from "number.lsrk" import base_display']
    for name in ['records','decimal','writer','digits','text']:
        parts.append(Path('vendor/num',name+'.lsrk').read_text())
    for name in ['types','reader','code/layout','code/decode','code/bytecode','code/number']:
        parts.append(Path('vendor/plan',name+'.lsrk').read_text())
    text=Path("vendor/base/006/text.lsrk").read_text()
    for name in ["base_scalar","base_validate"]:
        parts.append(re.search(r"(?m)^pub fn "+name+r"\([^\n]*(?:\n\t[^\n]*)*",text)[0])
    lines="\n".join(parts+[Path(f+".lsrk").read_text() for f in files]).splitlines()
    lines=[s for s in lines if not s.startswith('from "text.lsrk" import base_validate')]
    return "\n".join(sorted(lines,key=lambda line: not line.startswith("from ")))+"\n"
