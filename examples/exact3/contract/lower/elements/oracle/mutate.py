"""Small fixed-vector replays. Resolve dependencies before copying the lane."""
from pathlib import Path
import hashlib,json,os,re,subprocess,sys

def focus(source, names):
    groups={}
    head=[]
    for part in re.split(r'(?=^(?:pub )?(?:fn|const|record) )',re.sub(r'(?m)^@export_abi\s*','',source),flags=re.M):
        m=re.match(r'(?:pub )?(?:fn|const|record) (\w+)',part)
        if m: groups[m[1]]=part
        else: head.append(part)
    todo=list(names)
    seen=set()
    while todo:
        key=todo.pop()
        if key in seen or key not in groups: continue
        seen.add(key)
        code=re.sub(r'"(?:[^"\\]|\\.)*"|//[^\n]*','',groups[key])
        todo.extend(re.findall(r'\b\w+',code))
    body=''.join(v for k,v in groups.items() if k in seen)
    assert all(n in groups for n in names)
    tokens=set(re.findall(r'\b\w+',body))
    imports=''.join(l+'\n' for l in ''.join(head).splitlines() if l.startswith('from ') and l.split()[-1] in tokens)
    return imports+body

def digest(parts):
    h=hashlib.sha256()
    for item in parts:
        h.update(item)
        h.update(b'\x00')
    return h.hexdigest()

def sweep(root,work,parts,tests,source,run):
    driver=root/'oracle/mutate.py'
    name_map={'assembly':['assembly'],'bindings':['bindings','binding_failure'],'context':['control'],
              'inline':['inline','branches','regions','invalid_tree'],
              'walk':['button','frames','invalid_frame'],
              'gestures':['gestures'],'messages':['messages'],
              'policy':['policy','attrs','origin'],'preparation':['preparation']}
    out={}
    for file in parts:
        seed=Path(file).stem
        names=['test_cl_elements_'+n for n in name_map[seed]]
        text=(root/file).read_text()
        body='\n'.join(l for l in text.splitlines() if not l.startswith('from '))
        assert body in source
        template=source.replace(body,'// MUTATED FILE')+tests
        key=digest([driver.read_bytes(),(work/'types.lsrk').read_bytes(),os.environ['K_PIN'].encode(),focus(source+tests,names).encode(),text.encode(),str(names).encode()])
        result=root/'oracle/sweeps'/(seed+'.json')
        if result.exists() and json.loads(result.read_text())['hash']==key:
            out[file]=json.loads(result.read_text())
            continue
        (work/'template').write_text(template)
        os.environ['ELEMENT_WORK']=str(work)
        cmd='python3 -B oracle/mutate.py '+file+' '+' '.join(names)
        path=work/(seed+'.tsv')
        run('km-'+seed,'kmutate',file,'--root','.','--run',cmd,'--max','40','--jobs','2','--timeout','30','--out',path,cwd=root)
        rows=[r.split('\t') for r in path.read_text().splitlines()]
        out[file]=dict(hash=key,rows=[dict(zip(rows[0],r)) for r in rows[1:]])
        for row in out[file]['rows']:
            row.pop('seconds',None)
        result.parent.mkdir(exist_ok=True)
        result.write_text(json.dumps(out[file],indent=2)+'\n')
        print(file,len(rows)-1,sum('SURVIVED' in r for r in rows),flush=True)
    return out

if __name__=='__main__':
    work=Path(os.environ['ELEMENT_WORK'])
    body=(work/'template').read_text().replace('// MUTATED FILE','\n'.join(l for l in Path(sys.argv[1]).read_text().splitlines() if not l.startswith('from ')))
    Path('types.lsrk').write_bytes((work/'types.lsrk').read_bytes())
    suite=focus(body,sys.argv[2:])
    Path('focused.lsrk').write_text(suite)
    sys.exit(subprocess.run([os.environ['LASER'],'test','focused.lsrk','--json']).returncode)
