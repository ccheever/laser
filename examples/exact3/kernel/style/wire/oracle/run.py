from pathlib import Path
import sys,os
root=Path(__file__).resolve().parents[2]
here=Path(__file__).resolve().parent
sys.path.insert(0,str(root/'oracle'))

def tests():
    vectors=[bytes.fromhex(line.split()[1]) for line in (here/'vectors.txt').read_text().splitlines()]
    text=(here/'replay.lsrk').read_text()
    for i in range(0,len(vectors),24):
        raw=b''.join(vectors[i:i+24])
        word=''.join('\\x%02x'%c for c in raw)
        text+=f'\n@export_abi\nfn test_ks_wire_{i}() -> bool:\n\tfacets fuel\n\treturn ks_replay_wire(b"{word}")\n'
    return text

def code():
    from focus import focus
    import re,runpy
    def source(files):
        return '\n'.join(re.sub('^from .* import .*$', '', (root/(p+'.lsrk')).read_text(), flags=re.M) for p in files)+'\n'
    base="vendor/base/snapshot/007/"
    body=source([base+"text",base+"libm/integral",base+"libm/cube","shared/color","shared/linked/dimension","types","words","ratio","style_viewport","environment/env","environment/names"]+["vendor/num/"+n for n in ["records","decimal","writer","lib","digits","text","utf8"]])
    from schema import provider as schema
    body+=schema()
    body+=runpy.run_path(str(root/"roles/oracle/provider.py"))["providers"](source)
    if (here/"provider.py").is_file():body+=runpy.run_path(str(here/"provider.py"))["providers"](source)
    main=source(["wire/"+p[:-5] for p in (here.parent/'SOURCES.txt').read_text().splitlines()])
    body+=runpy.run_path(str(root/"shared/vendor.py"))["motion_source"](source,body,main)
    return focus(body+main,main,tests())

if __name__=='__main__' and sys.argv[1:]==['--joined']:
    sys.argv.pop()
    import check as c, writers, json
    c.work.mkdir(parents=True,exist_ok=True)
    result=writers.mutation_pass(here,code(),tests(),c.run,c.laser,c.arms,c.work)
    result['commands']=c.stage['commands']
    (here.parent/'joined.json').write_text(json.dumps(result,indent=2)+'\n')
    print(result['tests'],len(result['refused']))
elif __name__=='__main__':
    path=Path(os.environ['KMUTATE_ROOT'])/'wire_replay.lsrk'
    path.write_text(code()+'\n'+tests())
    os.execv(os.environ['LASER'],[os.environ['LASER'],'test',str(path),'--json'])
