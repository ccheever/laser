from pathlib import Path
import sys,os
root=Path(__file__).resolve().parents[2]
here=Path(__file__).resolve().parent
sys.path.insert(0,str(root/'oracle'))

def tests():
    vectors=[bytes.fromhex(line.split()[1]) for line in (here/'vectors.txt').read_text().splitlines()]
    text=(here/'replay.lsrk').read_text()
    text+='\n'+(here/'render.lsrk').read_text()
    for i in range(0,len(vectors),24):
        raw=b''.join(vectors[i:i+24])
        word=''.join('\\x%02x'%c for c in raw)
        text+=f'\n@export_abi\nfn test_ks_gradients_{i}() -> bool:\n\tfacets fuel\n\treturn ks_replay_gradients(b"{word}")\n'
    import re
    return text+'\n'+re.sub('^from .* import .*$','',(root/'shared/color_tests.lsrk').read_text(),flags=re.M).replace('pub fn test_', 'fn test_')

def code():
    from focus import focus
    import re,runpy
    def source(files):
        return '\n'.join(re.sub('^from .* import .*$', '', (root/(p+'.lsrk')).read_text(), flags=re.M) for p in files)+'\n'
    base="vendor/base/snapshot/007/"
    body=source([base+"text",base+"libm/integral","types","shared/color","words","ratio","shapes/corner","shapes/outline","roles/platform","roles/role","colors/color_parse","colors/wide"]+["vendor/num/"+n for n in ["records","decimal","writer","lib","digits","text","utf8"]])
    body+=runpy.run_path(str(root/"shapes/oracle/provider.py"))["providers"](source)
    if (here/"provider.py").is_file():body+=runpy.run_path(str(here/"provider.py"))["providers"](source)
    main=source(["gradients/"+p[:-5] for p in (here.parent/'SOURCES.txt').read_text().splitlines()])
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
    path=Path(os.environ['KMUTATE_ROOT'])/'gradients_replay.lsrk'
    path.write_text(code()+'\n'+tests())
    os.execv(os.environ['LASER'],[os.environ['LASER'],'test',str(path),'--json'])
