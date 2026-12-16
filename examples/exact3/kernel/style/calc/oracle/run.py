from pathlib import Path
import sys,os
root=Path(__file__).resolve().parents[2]
here=Path(__file__).resolve().parent
sys.path.insert(0,str(root/'oracle'))

def tests():
    vectors=[bytes.fromhex(line.split()[1]) for line in (here/'vectors.txt').read_text().splitlines()]
    text=(here/'replay.lsrk').read_text()
    i=0
    while i<len(vectors):
        count=1 if vectors[i][0]>=9 else min(24,len(vectors)-i)
        if count>1:
            count=next((j for j in range(1,count) if vectors[i+j][0]>=9),count)
        raw=b''.join(vectors[i:i+count])
        word=''.join('\\x%02x'%c for c in raw)
        text+=f'\n@export_abi\nfn test_ks_calc_{i}() -> bool:\n\tfacets fuel\n\treturn ks_replay_calc(b"{word}")\n'
        i+=count
    return text

def core():
    from focus import focus
    import re,runpy
    def source(files):
        return '\n'.join(re.sub('^from .* import .*$', '', (root/(p+'.lsrk')).read_text(), flags=re.M) for p in files)+'\n'
    base="vendor/base/snapshot/007/"
    body=source([base+"text",base+"radix",base+"libm/integral","shared/records","shared/comparison","shared/types","shared/linked/dimension","shared/environment","shared/props","shared/linked/value","words","ratio","style_viewport","environment/env"]+["vendor/num/"+n for n in ["records","decimal","writer","lib","digits","text","utf8"]])
    if (here/"provider.py").is_file():body+=runpy.run_path(str(here/"provider.py"))["providers"](source)
    main=source(["calc/"+p[:-5] for p in (here.parent/'SOURCES.txt').read_text().splitlines() if p!='actions.lsrk'])
    return focus(body+main,main,tests())

def code():
    import re
    actions=(here.parent/"actions.lsrk").read_text()
    # The lead's linked modules call the calc implementation. Join their
    # original declarations once, just as the full style join does.
    body = core() + re.sub('^from .* import .*$', '',actions,flags=re.M)+'\n'
    from focus import focus
    for name in ("calculation","byte_keys"):
        shared = (root/"shared/linked"/(name+".lsrk")).read_text()
        body = focus(body + shared, body, "")
    return body

if __name__=='__main__' and sys.argv[1:]==['--joined']:
    sys.argv.pop()
    import check as c, writers, json
    c.work.mkdir(parents=True,exist_ok=True)
    result=writers.mutation_pass(here,code(),tests()+(here/"boundaries/replay.lsrk").read_text(),c.run,c.laser,c.arms,c.work)
    result['commands']=c.stage['commands']
    (here.parent/'joined.json').write_text(json.dumps(result,indent=2)+'\n')
    print(result['tests'],len(result['refused']))
elif __name__=='__main__':
    path=Path(os.environ['KMUTATE_ROOT'])/'calc_replay.lsrk'
    path.write_text(code()+'\n'+tests()+(here/'boundaries/replay.lsrk').read_text())
    os.execv(os.environ['LASER'],[os.environ['LASER'],'test',str(path),'--json'])
