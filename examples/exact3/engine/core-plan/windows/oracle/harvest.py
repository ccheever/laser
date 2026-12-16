"""Use pinned private methods verbatim with typed loans supplied by fixtures."""
from pathlib import Path
import json, os, re, shutil, subprocess as sp

def block(text,anchor):
    i=text.index(anchor)
    j=text.index('{',i)+1
    depth=1
    while depth:
        depth+=int(text[j]=='{')-int(text[j]=='}')
        j+=1
    return text[i:j]+'\n'

def prepare(src,work):
    inv=(src/'list/invalidation.rs').read_text()
    text=inv[inv.index('#[derive'):inv.index('    pub(super) fn enclosing_reads')]
    text+='    '+inv[inv.index('pub(super) fn enclosing_change'):]
    (work/'changes.rs').write_text(text)
    (work/'identical.rs').write_text(block((src/'rows.rs').read_text(),'pub(super) fn identical('))
    shutil.copy('oracle/invalidation.rs',work)
    ls=(src/'list.rs').read_text()
    forest=(src/'list/forest.rs').read_text()
    feedback=(src/'list/feedback.rs').read_text()
    render=(src/'list/render.rs').read_text()
    tests=(src/'list/work_tests.rs').read_text().split('fn row_charge_rejects_overflow_and_keeps_the_exact_limit()')[1]
    jump=(src/'list/revealed_tests.rs').read_text().split('fn a_measured_zero_height_gap_does_not_spend_a_mac_row_on_a_jump()')[1]
    slots=re.search(r'for slots in (.*?) \{',jump)[1]
    offsets=re.search(r'for offset in (\[.*?\])',jump)[1]
    row=re.search(r'let row = (.*?);',tests)[1]
    charges=re.search(r'for \(total, added\) in \[(.*?)\]',tests)[1]
    s=f'''const OFFSETS:[f64;8]={offsets};
const CHARGES:[(usize,usize);4]={{let max=MAX_STRING;let row={row};[(row,row),{charges}]}};
'''
    s+='# [derive(Clone, Copy)]\n'+block(ls,'enum Child')+block(ls,'enum MountKey')
    s+=block(ls,'fn below(')+block(forest,'fn slot_key(')
    s+='#[derive(Clone,Copy)]\n'+block(forest,'pub(super) struct Budget').replace('pub(super) ','')
    s+=block(forest,'impl Budget').replace('pub(super) ','')
    s+=re.search('const JUMP_THRESHOLD:.*?;',feedback)[0]+'\n'
    s+='#[derive(Clone,Copy)]\n'+block(feedback,'enum JumpBuffer')+block(feedback,'pub struct WindowFeedback')
    s+='impl List {\n'+''.join(block(ls,'fn '+f+'(') for f in ['len','get_row','row','mount_key','key','charge_row'])
    s+=block(feedback,'fn row_window(')+block(feedback,'fn feedback(')+'}\n'
    (work/'original.rs').write_text(s)
    a=render.index('let cell = style.reads.difference')
    (work/'exclusive.rs').write_text('{'+render[a:render.index('cell.map',a)]+'cell}')
    (work/'cases.rs').write_text(Path('oracle/cases.rs').read_text().replace('in SLOTS','in '+slots))
    shutil.copy(src/'list/nodes.rs',work)
    for f in ['geometry.rs','sum_tree.rs']:
        shutil.copy(src.parent/'lists/index'/f,work)

def libs(messages):
    dirs=set()
    args=[]
    for line in messages.splitlines():
        row=json.loads(line)
        for f in row.get('filenames',[]):
            if f.endswith(('.rlib','.so','.dylib')):
                dirs.add(str(Path(f).parent))
                name=row['target']['name']
                if name in ['exact_core','exact_core_plan','exact_plan','exact_core_regions']:
                    args.extend(['--extern',name+'='+f])
    assert len(args)==8,args
    for path in sorted(dirs): args.extend(['-L','dependency='+path])
    return args

def cases(src,work,rust,mode,run,rungs):
    prepare(src,work)
    cmd='cargo build --offline --locked -p exact-core-plan --message-format=json'.split()
    cargo=sp.run(cmd,cwd=rust,stdout=sp.PIPE,text=True)
    rungs['2'].append(dict(command=' '.join(cmd),exit=cargo.returncode))
    cargo.check_returncode()
    run(2,'rustc','-O','--edition=2021','cases.rs',*libs(cargo.stdout))
    data=run(2,'./cases')
    path=Path('oracle/cases.tsv')
    if mode=='harvest': path.write_text(data)
    assert data==path.read_text()
    rungs['2'][-1].update(vectors=len(data.splitlines()))

    # Exercise the production node marshalling and synthetic key body
    # against the entire same Rust fixture, including original child arrays.
    from adapter.overlay import node_key
    node_key(work/'original.rs')
    shutil.copy('oracle/adapter/nodes.rs',work)
    with (work/'cases.rs').open('a') as output:
        output.write('\nmod abi { include!("abi/windows.rs"); }\n')
    run(2,'rustc','-O','--edition=2021','cases.rs',*libs(cargo.stdout),'-L','abi','-lstatic=windows','-o','linked')
    assert run(2,'./linked')==data
    rungs['2'][-1].update(node_cases=sum(line.startswith('1\t') for line in data.splitlines()))

    return libs(cargo.stdout)

def suite(bands):
    import struct
    data=bytearray()
    feedback=bytearray()
    for row in Path('oracle/cases.tsv').read_text().splitlines():
        op,x,y=map(json.loads,row.split('\t'))
        if op==6 and bands:
            for v in x+y:feedback.extend(struct.pack('<Q',v))
        if (op==5)!=bands:continue
        if not bands:data.extend([op,len(x),len(y)])
        for v in x+y:data.extend(struct.pack('<Q',v))
    fn='bands' if bands else 'vectors'
    name='bands' if bands else 'cases'
    encoded=''.join('\\x%02x'%b for b in data)
    if bands:
        encoded+='", feedback: b"'+''.join('\\x%02x'%b for b in feedback)
    return Path(f'oracle/{name}.lsrk').read_text()+f'\npub fn test_cp_windows_{fn}() -> u32:\n\tfacets no_gc, fuel\n\treturn cp_windows_{fn}(data: b"{encoded}")\n'

def zeroes(src,work,mode,run,rungs):
    ls=(src/'list.rs').read_text()
    original='#[derive(Default)]\n'+block(ls,'struct Zeroes {')+block(ls,'impl Zeroes {')
    (work/'original_zero.rs').write_text(original)
    shutil.copy('oracle/zero.rs',work)
    run(2,'rustc','-O','--edition=2021','zero.rs')
    data=run(2,'./zero')
    path=Path('oracle/zero.txt')
    if mode=='harvest': path.write_text(data)
    assert data==path.read_text()
    rungs['2'][-1].update(vectors=len(data.splitlines()))

def zero_suite():
    rows=Path('oracle/zero.txt').read_text().splitlines()
    encoded=''.join('\\x%02x'%v for row in rows for v in json.loads(row))
    return Path('oracle/zero.lsrk').read_text()+f'\npub fn test_cp_windows_zero() -> u32:\n\tfacets no_gc, fuel\n\treturn cp_windows_zero_vectors(data: b"{encoded}")\n'

def scroll(src, work, mode, run, rungs):
    feedback=(src/'list/feedback.rs').read_text()
    original=re.search(r'const APPKIT_OPENING_RESERVE:.*?;',feedback)[0]+'\n'
    original+='impl List {\n'+block(feedback,'fn appkit_scroll_lead(')+'}\n'
    (work/'lead.rs').write_text(original)
    shutil.copy('oracle/scroll.rs',work)
    run(2,'rustc','-O','--edition=2021','scroll.rs')
    data=run(2,'./scroll')
    path=Path('oracle/scroll.txt')
    if mode=='harvest': path.write_text(data)
    assert path.read_text()==data
    rungs['2'][-1].update(vectors=len(data.splitlines()),seed='0xadec1248')
    from adapter.overlay import body
    body(work/'lead.rs','appkit_scroll_lead',Path('oracle/adapter/scroll.rs').read_text())
    with (work/'scroll.rs').open('a') as output:
        output.write('\nmod abi { include!("abi/windows.rs"); }\n')
    run(2,'rustc','-O','--edition=2021','scroll.rs','-L','abi','-lstatic=windows','-o','appkit')
    assert run(2,'./appkit')==data

def scroll_suite():
    import struct
    records=Path('oracle/scroll.txt').read_text().splitlines()
    data=b''.join(struct.pack('<12Q',*json.loads(row)) for row in records)
    encoded=''.join('\\x%02x'%v for v in data)
    return Path('oracle/scroll.lsrk').read_text()+f'\npub fn test_cp_windows_scroll() -> u32:\n\tfacets no_gc, fuel\n\treturn cp_windows_scroll_cases(data: b"{encoded}")\n'
