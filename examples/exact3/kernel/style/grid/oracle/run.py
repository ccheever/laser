from pathlib import Path
import sys,os
root=Path(__file__).resolve().parents[2]
here=Path(__file__).resolve().parent
sys.path.insert(0,str(root/'oracle'))

def tests():
    vectors=[bytes.fromhex(line.split()[1]) for line in (here/'vectors.txt').read_text().splitlines()]
    raw_cases=[v for v in vectors if v[0]>=7]
    vectors=[v for v in vectors if v[0]<7]
    text=(here/'replay.lsrk').read_text()
    for i in range(0,len(vectors),24):
        raw=b''.join(vectors[i:i+24])
        word=''.join('\\x%02x'%c for c in raw)
        text+=f'\n@export_abi\nfn test_ks_grid_{i}() -> bool:\n\tfacets fuel\n\treturn ks_replay_grid(b"{word}")\n'
    if raw_cases:
        text+='\n// Raw grid cases\n'+(here/'extended.lsrk').read_text()
        for i,v in enumerate(raw_cases):
            word=''.join('\\x%02x'%c for c in v)
            text+=f'\n@export_abi\nfn test_ks_grid_raw_{i}() -> bool:\n\tfacets fuel\n\treturn ks_grid_raw_case(b"{word}")\n'
    return text

def code(full=False):
    from focus import focus
    import re
    def source(files):
        return '\n'.join(re.sub('^from .* import .*$', '', (root/(p+'.lsrk')).read_text(), flags=re.M) for p in files)+'\n'
    base="vendor/base/snapshot/007/"
    body=source([base+"text",base+"radix",base+"libm/integral",base+"libm/cube",base+"libm/power","shared/records","shared/comparison","shared/types","shared/linked/dimension","shared/environment","shared/props","shared/linked/value","words","ratio","style_viewport","environment/env"]+["vendor/num/"+n for n in ["records","decimal","writer","lib","digits","text","utf8"]])
    calc=source(["calc/"+p[:-5] for p in (root/'calc/SOURCES.txt').read_text().splitlines()])
    main=source(["grid/"+p[:-5] for p in (here.parent/'SOURCES.txt').read_text().splitlines()])
    if full:
        return focus(body+calc+main,calc+main,'')
    return focus(body+calc+main,main,tests())

def integrated():
    return code(True)

if __name__=='__main__' and sys.argv[1:]==['--joined']:
    sys.argv.pop()
    import check as c, writers, json
    c.work.mkdir(parents=True,exist_ok=True)
    result=writers.mutation_pass(here,code(),tests(),c.run,c.laser,c.arms,c.work)
    result['commands']=c.stage['commands']
    (here.parent/'joined.json').write_text(json.dumps(result,indent=2)+'\n')
    print(result['tests'],len(result['refused']))
elif __name__=='__main__':
    path=Path(os.environ['KMUTATE_ROOT'])/'grid_replay.lsrk'
    path.write_text(code()+'\n'+tests())
    os.execv(os.environ['LASER'],[os.environ['LASER'],'test',str(path),'--json'])
