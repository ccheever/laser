"""Exercise derives with the published expressions, lower and plan functions."""
import os
import shutil
import re
import subprocess
from pathlib import Path

def expressions(work):
    # Use the peer's published source order, including its plan and
    # stdlib dependencies. Stage current base by identity, never by tag.
    latest=max(Path('../../base/snapshot').glob('[0-9]*'))
    names=[]
    for path in Path('order').read_text().splitlines():
        if path.startswith('vendor/base/'):
            src=Path(path)
            shared=latest/src.name
            assert src.read_bytes()==shared.read_bytes(), f'stale peer base: {src}'
            shutil.copyfile(shared,work/src.name)
        elif not path.startswith('vendor/'):
            names.append(Path(path).stem)
    files=names
    shutil.copyfile('../types.lsrk',work/'types.lsrk')
    print('expressions base verified against',latest.name,flush=True)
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
    text=(latest/"text.lsrk").read_text()
    for name in ["base_scalar","base_validate"]:
        parts.append(re.search(r"(?m)^pub fn "+name+r"\([^\n]*(?:\n\t[^\n]*)*",text)[0])
    json=(latest/"json.lsrk").read_text()
    parts.append(re.search(r"(?m)^const BASE_JSON_HEX:.*",json)[0])
    parts.append(re.search(r"(?m)^fn base_escape\([^\n]*(?:\n\t[^\n]*)*",json)[0])
    if 'dataset_map' in files:
        for name,src in [('base_emit',text),('base_encode_scalar',text),('base_unit',json),('base_unquote',json)]:
            parts.append(re.search(r"(?m)^(?:pub )?fn "+name+r"\([^\n]*(?:\n\t[^\n]*)*",src)[0])
    lines="\n".join(parts+[Path(f+".lsrk").read_text() for f in files if f!='paint']).splitlines()
    lines=[s for s in lines if not s.startswith('from "text.lsrk" import base_validate')]
    return "\n".join(sorted(lines,key=lambda line: not line.startswith("from ")))+"\n"

def combined(work):
    out=work/'combined'
    out.mkdir(exist_ok=True)
    root=Path.cwd()
    try:
        os.chdir('../expressions')
        deps=expressions(out)
    finally:
        os.chdir(root)
    # The active walk uses the plan decoder already in the expression
    # closure. Only the lookup helper from auth is needed by walk.
    lookup=re.search(r'(?m)^fn web_active_index\([^\n]*(?:\n\t[^\n]*)*',
                     Path('../active/auth.lsrk').read_text())[0]
    deps+='\n'+Path('../facts/payloads.lsrk').read_text()+'\n'+lookup
    deps+='\n'+Path('../active/walk.lsrk').read_text()
    deps+='\n'+re.search(r'(?m)^@export_abi\npub fn web_active_numeric\([^\n]*(?:\n\t[^\n]*)*',
                          Path('../active/active.lsrk').read_text())[0]
    shutil.copyfile('../shared/plan_view.lsrk',out/'plan_view.lsrk')
    for line in Path('order').read_text().splitlines():
        if line.startswith('linked/'):
            deps+='\n'+Path(line).read_text()
    ours=(work/'webderives.lsrk').read_text()
    base=(out/'text.lsrk').read_text()
    lines=[re.search(r'(?m)^pub fn base_compare\([^\n]*(?:\n\t[^\n]*)*',base)[0]]
    imports={}
    for line in (deps+'\n'+ours).splitlines():
        if not line.startswith('from '):
            lines.append(line)
            continue
        module,names=line.split(' import ')
        for name in map(str.strip,names.split(',')):
            if name in ('base_validate','base_compare'):continue
            imports.setdefault(module,set()).add(name)
    source=out/'webjoined.lsrk'
    source.write_text('\n'.join([m+' import '+', '.join(sorted(v)) for m,v in imports.items()]+lines)+'\n')
    return source

if __name__=='__main__':
    path=combined(Path(os.environ['TMPDIR']))
    subprocess.run([os.environ['LASER'],'build',path,'--release','--lean','--static-lib',path.with_suffix('.a')],check=True)
