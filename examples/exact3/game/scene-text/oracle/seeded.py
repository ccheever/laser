"""Compile the directed faults once. Share only unchanged declarations.

Each clone contains the edited declaration and every caller on its way
to a probe or the target vector family. The runner replays the original
before the clone, stopping each clone on its first failing assertion.
"""
import hashlib,json,os,re
from pathlib import Path

def inputs(pin,source):
    paths=[Path('modules'), *Path('vendor').rglob('*'),
           *Path('oracle').glob('*.lsrk'), *Path('oracle').glob('*.hex'),
           *Path('oracle').glob('*.py'), Path('oracle/lex_limits.tsv')]
    return dict(compiler=pin,joined=hashlib.sha256(source.encode()).hexdigest(),
                files={str(p):hashlib.sha256(p.read_bytes()).hexdigest()
                       for p in sorted(paths) if p.is_file()})

def directed(source,mutants,out,run,laser,pin):
    key=inputs(pin,source)
    saved=Path('oracle/seeded.json')
    if saved.exists():
        receipt=json.loads(saved.read_text())
        if receipt['inputs']==key:
            assert [(b,r['family'],r['change']) for b,r in receipt['results'].items()]==[
                (b,f,a) for f,b,a in mutants]
            assert all(r['failures']>0 for r in receipt['results'].values())
            print('verified directed mutations',len(mutants),flush=True)
            return receipt['results'],'verified'

    tests='\n'.join(Path('oracle',f).read_text() for f in ('replay.lsrk','transport.lsrk','keychecks.lsrk'))
    unit=source+'\n'+tests+'\n'
    pattern=r'^(?:@export_abi\n)?(?:pub )?(?:record|fn|const) (\w+).*?(?=^(?:@export_abi|(?:pub )?(?:record|fn|const) )|\Z)'
    matches=list(re.finditer(pattern,unit,re.M|re.S))
    defs={m[1]:m[0] for m in matches}
    assert len(defs)==len(matches)
    words=re.compile(r'//[^\n]*|b?"(?:\\.|[^"\\])*"|\b(\w+)\b')
    def names(body):
        return {m[1] for m in words.finditer(body)} & defs.keys()
    uses={k:names(v) for k,v in defs.items()}
    def closure(nodes):
        reached=set(nodes)
        while True:
            more=set().union(*(uses[n] for n in reached))-reached
            if not more:return reached
            reached.update(more)
    probes={n:closure([n]) for n in defs if n.startswith('test_')}
    clones=[]
    dispatch=['@export_abi','pub fn verify_fault(id: u32, changed: bool, data: Slice[u8]) -> u32:',
              '\tfacets no_gc, fuel']
    labels=[]
    cases=[]
    for i,(family,before,after) in enumerate(mutants):
        fn='st_'+{'cycles':'graphs'}.get(family,family)
        if fn+'_vectors' in defs:fn+='_vectors'
        assert source.count(before)==1,before
        start=unit.index(before)
        target,=[m[1] for m in matches if m.start()<=start<m.end()]
        old=defs[target]
        mutated=unit.replace(before,after,1)[unit.index(old):unit.index(old)+len(old)+len(after)-len(before)]
        assert mutated!=old,before
        assert re.search(r'^(?:pub )?fn ',defs[target],re.M),target
        affected={target}
        while True:
            more={n for n,u in uses.items() if u & affected}-affected
            if not more: break
            affected.update(more)
        checks=[n for n in probes if n in affected]
        assert checks or fn in affected,(before,fn)
        chosen=closure([*checks,fn]) & affected
        rename={n:f'fault{i}_{n}' for n in chosen}
        for n,body in defs.items():
            if n not in chosen:continue
            if n==target:body=mutated
            body=words.sub(lambda m:rename.get(m[1],m[0]),body)
            clones.append(body.removeprefix('@export_abi\n').removeprefix('pub '))
        dispatch.append(f'\tif id=={i}:')
        dispatch.append('\t\tif changed:')
        for prefix,aliases in [('\t\t\t',rename),('\t\t',{})]:
            for j,name in enumerate(checks,1):
                call=aliases.get(name,name)+'()'
                fail='not '+call if '-> bool:' in defs[name].splitlines()[0] else call+'!=0'
                dispatch.append(f'{prefix}if {fail}: return {j}')
            dispatch.append(f'{prefix}if {aliases.get(fn,fn)}(data)!=0: return {len(checks)+1}')
            dispatch.append(f'{prefix}return 0')
        labels.append(checks+[fn])
        data=bytes.fromhex(Path('oracle',family+'.hex').read_text())
        (out/f'case{i}').write_bytes(data)
        cases.append(str(len(data)))
    dispatch.append('\treturn 0xffffffff')
    (out/'directed.lsrk').write_text(unit+'\n'.join(clones+dispatch)+'\n')
    (out/'directed.c').write_text('''#include "abi/directed.h"
#include <stdio.h>
#include <stdlib.h>
int main(void) {
    const uint32_t sizes[]={'''+','.join(cases)+'''};
    for(uint32_t i=0;i<sizeof(sizes)/sizeof(*sizes);i++) {
        uint32_t n=sizes[i],r=0;
        char path[32];
        snprintf(path,sizeof path,"case%u",i);
        FILE *f=fopen(path,"rb");
        uint8_t *data=malloc(n);
        if(!f || !data || fread(data,1,n,f)!=n) return 2;
        fclose(f);
        LaserSliceU8 s={data,n};
        if(laser_verify_fault(i,0,s,&r) || r) return 3;
        r=0;
        if(laser_verify_fault(i,1,s,&r) || !r) {
            fprintf(stderr,"fault %u needs isolation\\n",i);
            return 4;
        }
        printf("%u %u\\n",i,r);
        free(data);
    }
    return 0;
}
''')
    build=json.loads(run(laser,'build','directed.lsrk','--dev','--lean','--force-all-checks',
                         '--emit-abi','abi','--static-lib','directed.a','--json'))
    assert build['ok']
    run(os.environ.get('CC','cc'),'directed.c','directed.a','-lm','-o','directed')
    lines=run('./directed').splitlines()
    assert len(lines)==len(mutants)
    results={}
    for i,(family,before,after) in enumerate(mutants):
        index,failed=map(int,lines[i].split())
        assert index==i and 0<failed<=len(labels[i])
        results[before]=dict(family=family,change=after,failures=1,witness=labels[i][failed-1])
    assert len(results)==len(mutants)
    (out/'seeded.json').write_text(json.dumps(dict(inputs=key,results=results),indent=2)+'\n')
    return results,'executed'
