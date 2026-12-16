"""Link the unmodified private traversal on a narrow structural fixture."""
from group_runner import work, repo, oracle, evidence, run, rust, laser
import re, shutil

def methods():
    source=rust/'contract/cli/src/sources'
    uses=(source/'uses.rs').read_text()
    members=(source/'members.rs').read_text()
    def method(text,key):
        i=text.index(key)
        return text[i:text.index('\n    }',i)+6]
    stock=method(uses,'fn reached_with_fixes(').replace('fn reached_with_fixes(','fn stock(')
    loads=method(members,'fn loads(')
    body=(oracle/'adapter/fix_walk.rs').read_text()
    return 'impl Unit {\n'+loads+'\n}\nimpl Loader<\'_> {\n'+stock+'\n'+body+'\n}\n'

def compare(samples):
    (work/'fix_methods.rs').write_text(methods())
    shutil.copyfile(oracle/'fix_walk.rs',work/'fix_walk.rs')
    run(2,'fix_compare_build',['rustc','--edition=2024','-O','fix_walk.rs','-L','native=.','-l','static=fix_walk','-o','fix_compare'])
    raw=run(2,'fix_compare',['./fix_compare',str(samples)])
    print(raw,flush=True)
    m=re.fullmatch(r'(\d+) graphs (\d+) writable (\d+) excluded\s*',raw)
    assert m and int(m[1])==samples and all(int(v)>0 for v in m.groups())
    evidence['rungs']['2'][-1].update(graphs=int(m[1]),writable=int(m[2]),excluded=int(m[3]),seed=9157)

def build():
    shutil.copyfile(repo/'fix_walk.lsrk',work/'fix_walk.lsrk')
    run(1,'fix_build',[laser,'build','fix_walk.lsrk','--release','--lean','--emit-abi','abi',
                       '--static-lib','libfix_walk.a'])

def generate(raw):
    import json
    out=[]
    def literal(b):
        return 'b"'+''.join(f'\\x{v:02x}' for v in bytes.fromhex(b))+'"'
    for i,line in enumerate(raw.splitlines()):
        reached,root,app,ends,edges,paths,fixes,added,seen,write=line.split('\t')
        out.append(f'pub fn test_cli_reached_fixes_{i}() -> bool:')
        args=[f'reached: {reached}',f'root: {literal(root)}',f'app: {literal(app)}']
        for key,vals in [('ends',ends),('edges',edges),('paths',paths),('fixes',fixes),('added',added)]:
            if key=='paths':
                args.append('paths: '+literal(vals))
                continue
            cells=json.loads(vals)
            out.append(f'\tvar {key}: FixedArray[u32,{max(1,len(cells))}]=fixed_new()')
            for j,v in enumerate(cells):
                if v: out.append(f'\t{key}[{j}]={v}')
            args.append(f'{key}: {key}.as_slice().take({len(cells)})')
        for key,vals in [('seen',seen),('write',write)]:
            n=len(vals)//2
            out.append(f'\tvar {key}: FixedArray[u8,{max(1,n)}]=fixed_new()')
            for j in range(n):out.append(f'\t{key}[{j}]=9')
            args.append(f'edit {key}: {key}.as_mut_slice()')
        out.append('\tlet n=cli_reached_with_fixes('+','.join(args)+')')
        out.append(f'\treturn n=={sum(bytes.fromhex(seen))} and seen.as_slice().eq_at(0,{literal(seen)}) and write.as_slice().eq_at(0,{literal(write)})')
    return '\n'.join(out)+'\n'+(repo/'fix_walk_test.lsrk').read_text()

def tests():
    raw=run(2,'fix_vectors',['./fix_compare','24','--record'])
    assert raw==(oracle/'fix_walk.tsv').read_text()
    cases=generate(raw)
    evidence['rungs']['2'][-1]['vectors']=len(raw.splitlines())
    (work/'fix_cases.txt').write_text(cases)
    (work/'fix_test.lsrk').write_text((work/'fix_walk.lsrk').read_text()+'\n'+cases)
    import json
    report=json.loads(run(2,'fix_replay',[laser,'test','fix_test.lsrk','--json']))
    names=re.findall(r'^pub fn (test_cli_\w+)\(',cases,re.M)
    assert report['ok'] and report['passed']==len(names) and len(report['entries'])==1
    assert report['entries'][0]['status']=='complete'
    evidence['rungs']['2'][-1]['passed']=report['passed']
    run(1,'fix_wasm_build',[laser,'build','fix_test.lsrk','--release','--lean','--target=wasm32',
                             *[x for name in names for x in ('--wasm-export','laser_'+name)],'-o','fix.wasm'])
    raw=run(2,'fix_wasm',['node',repo.parent/'shared/oracle/wasm.js','fix.wasm',*names])
    assert raw.splitlines()==names
    evidence['rungs']['2'][-1]['passed']=len(raw.splitlines())
