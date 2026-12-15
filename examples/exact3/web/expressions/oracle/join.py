import re
from pathlib import Path
import shutil

files=[Path(line).stem for line in (Path(__file__).resolve().parents[1]/'order').read_text().splitlines() if not line.startswith('vendor/')]

def join(work):
    latest=sorted(p.name for p in Path('../../base/snapshot').iterdir() if p.is_dir() and p.name.isdecimal())[-1]
    assert latest=='006',f'Refresh base to snapshot {latest}'
    for src in Path('vendor/base/006').glob('*.lsrk'):
        assert src.read_bytes()==(Path('../../base/snapshot/006')/src.name).read_bytes()
        shutil.copyfile(src,work/src.name)
    print('base snapshot',latest,'verified',flush=True)
    shutil.copyfile('../types.lsrk',work/'types.lsrk')
    parts=[]
    for name in ['records','decimal','writer','digits','text']:
        parts.append(Path('vendor/num',name+'.lsrk').read_text())
    std=Path("vendor/engine/stdlib")
    parts.extend([(std/"records.lsrk").read_text(), (std/"decimal.lsrk").read_text()])
    parts.append((std/"text.lsrk").read_text().split("@export_abi")[1].strip())
    parts.append((std/"text.lsrk").read_text().split("@export_abi")[2].strip())
    numbers=(std/"number.lsrk").read_text()
    selected=numbers.split("const STDLIB_NAN")[0]+'\n'+numbers[numbers.index("fn stdlib_parse_number"):]
    assert selected==(std/"parse.lsrk").read_text()
    parts.append(selected)
    for name in ['types','reader','code/layout','code/decode','code/bytecode','code/number']:
        parts.append(Path('vendor/plan',name+'.lsrk').read_text())
    for name in ['expr_calls','expr_helpers']:
        parts.append(Path('../lower',name+'.lsrk').read_text())
    text=Path("vendor/base/006/text.lsrk").read_text()
    for name in ["base_scalar","base_validate"]:
        parts.append(re.search(r"(?m)^pub fn "+name+r"\([^\n]*(?:\n\t[^\n]*)*",text)[0])
    json=Path("vendor/base/006/json.lsrk").read_text()
    parts.append(re.search(r"(?m)^const BASE_JSON_HEX:.*",json)[0])
    parts.append(re.search(r"(?m)^fn base_escape\([^\n]*(?:\n\t[^\n]*)*",json)[0])
    if 'dataset_map' in files:
        for name,src in [('base_emit',text),('base_encode_scalar',text),('base_unit',json),('base_unquote',json)]:
            parts.append(re.search(r"(?m)^(?:pub )?fn "+name+r"\([^\n]*(?:\n\t[^\n]*)*",src)[0])
    lines="\n".join(parts+[Path(f+".lsrk").read_text() for f in files if f!='paint']).splitlines()
    lines=[s for s in lines if not s.startswith('from "text.lsrk" import base_validate')]
    return "\n".join(sorted(lines,key=lambda line: not line.startswith("from ")))+"\n"
