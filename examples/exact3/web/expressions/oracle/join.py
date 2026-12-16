import re,hashlib
from pathlib import Path
import shutil

files=[Path(line).stem for line in (Path(__file__).resolve().parents[1]/'order').read_text().splitlines() if not line.startswith('vendor/')]

def join(work,stage=None):
    snapshots=Path('../../base/snapshot')
    latest=max((p for p in snapshots.iterdir() if p.is_dir() and p.name.isdecimal()),key=lambda p:int(p.name))
    base,=[p for p in Path('vendor/base').iterdir() if p.is_dir()]
    expected={Path(f) for f in Path('order').read_text().splitlines() if f.startswith('vendor/base/')}
    assert expected and set(base.rglob('*.lsrk'))==expected
    if stage is not None:
        stage['base']=dict(snapshot=latest.name,files={src.name:hashlib.sha256(src.read_bytes()).hexdigest() for src in sorted(expected)})
    for src in sorted(expected):
        assert src.read_bytes()==(latest/src.name).read_bytes(),f'Refresh {src} from {latest}'
        print(src,'matches snapshot',latest.name,flush=True)
        shutil.copyfile(src,work/src.name)
    peers={}
    for vendor in ('num','engine/stdlib','plan'):
        for src in sorted((Path('vendor')/vendor).rglob('*.lsrk')):
            if src in [Path('vendor/engine/stdlib/parse.lsrk'),Path('vendor/num/display.lsrk')]: continue
            peer=Path('../..')/src.relative_to('vendor')
            assert src.read_bytes()==peer.read_bytes(),f'Refresh {src} from {peer}'
            peers[str(src)]=hashlib.sha256(src.read_bytes()).hexdigest()
    # Only the display helpers are needed. Other web groups may provide
    # different generations of the unrelated num_debug entry point.
    display=Path('vendor/num/display.lsrk')
    prefix=display.with_name('text.lsrk').read_bytes().split(b'@export_abi',1)[0].rstrip()+b'\n'
    assert prefix==display.read_bytes()
    peers[str(display)]=hashlib.sha256(prefix).hexdigest()
    if stage is not None: stage['peers']=peers
    shutil.copyfile('../types.lsrk',work/'types.lsrk')
    parts=[]
    for name in ['records','decimal','writer','digits','display']:
        parts.append(Path('vendor/num',name+'.lsrk').read_text())
    std=Path("vendor/engine/stdlib")
    parts.extend([(std/"records.lsrk").read_text(), (std/"decimal.lsrk").read_text()])
    parts.append((std/"text.lsrk").read_text().split("@export_abi")[1].strip())
    parts.append((std/"text.lsrk").read_text().split("@export_abi")[2].strip())
    parts.append((std/"text.lsrk").read_text().split("@export_abi")[3].strip())
    numbers=(std/"number.lsrk").read_text()
    selected=numbers.split("const STDLIB_NAN")[0]+'\n'+numbers[numbers.index("fn stdlib_parse_number"):]
    assert selected.encode()==(std/"parse.lsrk").read_bytes()
    peers[str(std/"parse.lsrk")]=hashlib.sha256(selected.encode()).hexdigest()
    parts.append(selected)
    for name in ['types','reader','code/layout','code/decode','code/bytecode','code/number']:
        parts.append(Path('vendor/plan',name+'.lsrk').read_text())
    for name in ['expr_calls','expr_helpers']:
        parts.append(Path('../lower',name+'.lsrk').read_text())
    text=(base/"text.lsrk").read_text()
    for name in ["base_scalar","base_validate"]:
        parts.append(re.search(r"(?m)^pub fn "+name+r"\([^\n]*(?:\n\t[^\n]*)*",text)[0])
    json=(base/"json.lsrk").read_text()
    parts.append(re.search(r"(?m)^const BASE_JSON_HEX:.*",json)[0])
    parts.append(re.search(r"(?m)^fn base_escape\([^\n]*(?:\n\t[^\n]*)*",json)[0])
    if 'dataset_map' in files:
        for name,src in [('base_emit',text),('base_encode_scalar',text),('base_unit',json),('base_unquote',json)]:
            parts.append(re.search(r"(?m)^(?:pub )?fn "+name+r"\([^\n]*(?:\n\t[^\n]*)*",src)[0])
    if "plan_inputs" in files:
        shutil.copyfile('../shared/plan_view.lsrk',work/'plan_view.lsrk')
        active=Path('../active')
        parts.append((active/'vendor/plan/entry.lsrk').read_text())
        parts.append(re.search(r'(?m)^fn web_active_index[^\n]*(?:\n\t[^\n]*)*',(active/'auth.lsrk').read_text())[0])
        parts.append((active/'walk.lsrk').read_text())
    lines="\n".join(parts+[Path(f+".lsrk").read_text() for f in files if f!='paint']).splitlines()
    lines=[s for s in lines if not s.startswith(('from "text.lsrk" import base_validate','from "walk.lsrk" import web_active_walk'))]
    return "\n".join(sorted(lines,key=lambda line: not line.startswith("from ")))+"\n"
