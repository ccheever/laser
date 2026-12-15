"""Compose one production library and run the writers' gates in handoff order."""
import csv, hashlib, json, re, shutil, tempfile
from pathlib import Path

def rows():
    with Path('GROUPS.tsv').open() as f:
        return list(csv.DictReader(f,delimiter='\t'))

def order(directory,manifest):
    for row in (directory/manifest).read_text().splitlines():
        row=row.partition('#')[0].strip()
        if not row: continue
        path=(directory/row).resolve()
        assert path.is_relative_to(Path.cwd()) and path.suffix=='.lsrk',row
        assert path.is_file(),row
        yield path

def extras(only=None):
    return [Path(r['group']) for r in rows() if r['group']!='values' and
            (only is None or r['group'] in only) and Path(r['group']).is_dir()]

def same_pin(group,root,child):
    for key in ('compiler','exact3'):
        if child.get(key)!=root[key]:
            raise ValueError(f'{group} {key} pin {child.get(key)} differs from joined pin {root[key]}')

def checks(run,info):
    pending={}
    failures=[]
    evidence={}
    for group in extras():
        gate=group/'check.sh'
        if not gate.is_file():
            if (group/'sources.order').is_file() or any(group.glob('*.lsrk')):
                failures.append(str(group)+' has sources but no check.sh')
            continue
        print('Checking',group,flush=True)
        try:
            # Writers regenerate evidence as part of checking. Isolate their
            # trees, including sibling imports. A stale committed receipt
            # cannot substitute for output from this invocation.
            with tempfile.TemporaryDirectory(prefix='group_') as scratch:
                staged=Path(scratch)/'3d'
                shutil.copytree(Path.cwd(),staged,ignore=shutil.ignore_patterns('__pycache__','.git'))
                cwd=staged/group
                ev=cwd/'evidence.json'
                ev.unlink(missing_ok=True)
                run('env','G3_JOIN_CHECK=1','bash','./check.sh',cwd=cwd)
                info['commands'][-1]['cwd']=str(group)
                raw=ev.read_bytes()
                result=json.loads(raw)
            if group.name in ('sun','clusters','effects','geometry','visibility','models','maps','animation','sockets','sky','atlas','producer'):
                same_pin(group,info,result)
                pending[group]=raw
            evidence[str(group)]=dict(command=len(info['commands'])-1,
                sha256=hashlib.sha256(raw).hexdigest(),rungs=result.get('rungs',{}))
        except (SystemExit,ValueError,OSError) as e:
            failures.append(str(group)+'\n'+str(e))
    info['group_checks']=evidence
    if failures: raise SystemExit('\n'.join(failures))
    return pending

def providers(paths,code):
    # Lift the reachable definitions without editing provider sources. If a
    # provider is already present in the base unit, use that declaration.
    items={}
    for p in paths:
        text=p.read_text()
        # The device and game-data providers both use gd_ privately.
        # Qualify only the colliding device names in the generated unit.
        if p.is_relative_to(Path('vendor/gpu/device').resolve()):
            text=re.sub(r'\bgd_(put|word|utf8|read|error)\b',r'g3_device_\1',text)
        for m in re.finditer(r'(?m)^(?:pub )?(?:record|fn|const|sum|owner) +(\w+)[^\n]*(?:\n\t[^\n]*)*',text):
            name=m[1]
            if name in items: assert items[name]==m[0],(p,name)
            items[name]=m[0]
    known=set(re.findall(r'(?m)^(?:pub )?(?:record|fn|const|sum|owner) +(\w+)',code))
    pending=set(re.findall(r'\b\w+\b',code)).intersection(items)-known
    required=set()
    while pending:
        name=pending.pop()
        required.add(name)
        pending.update(set(re.findall(r'\b\w+\b',items[name])).intersection(items)-required-known)
    return '\n\n'.join(v for k,v in items.items() if k in required)

def compose(code,info,only=None):
    files=[]
    deps=[]
    included=['values']
    for group in extras(only):
        if not (group/'sources.order').exists():
            if (group/'check.sh').exists() or any(group.glob('*.lsrk')):
                raise SystemExit(f'{group}: missing sources.order')
            continue
        if (group/'providers.order').exists(): deps.extend(order(group,'providers.order'))
        for p in order(group,'sources.order'):
            assert p.is_relative_to(group.resolve()) and p not in files,p
            files.append(p)
        included.append(str(group))
    extension='\n'.join(re.sub('(?m)^from .*\n','',p.read_text()) for p in files)
    selected=providers(dict.fromkeys(deps),code+'\n'+extension) if deps else ''
    info['joined']=dict(groups=included,sources=[str(p.relative_to(Path.cwd())) for p in files])
    return code+'\n'+selected+'\n'+extension
