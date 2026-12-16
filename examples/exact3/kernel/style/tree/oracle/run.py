from pathlib import Path
import sys,os
root=Path(__file__).resolve().parents[2]
here=Path(__file__).resolve().parent
sys.path.insert(0,str(root/'oracle'))

def tests(part=None):
    vectors=[bytes.fromhex(line.split()[1]) for line in (here/'vectors.txt').read_text().splitlines()]
    text=(here/'replay.lsrk').read_text()
    retained=b''.join(v for v in vectors if v[0]==20)
    imports={v[0]:v[8:] for v in vectors if v[0]>20}
    vectors=[v for v in vectors if v[0]<20]
    i=0
    while i<len(vectors):
        end=i+1
        raw=vectors[i]
        while end<min(i+24,len(vectors)) and len(raw)+len(vectors[end])<12000:
            raw+=vectors[end]
            end+=1
        word=''.join('\\x%02x'%c for c in raw)
        text+=f'\n@export_abi\nfn test_ks_tree_{i}() -> bool:\n\tfacets fuel\n\treturn ks_replay_tree(b"{word}")\n'
        i=end
    if part=="base": return text
    extra=(here/'retained.lsrk').read_text()
    word=''.join('\\x%02x'%c for c in retained)
    extra+=f'\n@export_abi\nfn test_ks_tree_retained() -> bool:\n\tfacets fuel\n\treturn ks_tt_retained_cases(b"{word}")\n'
    extra+="\n"+(here/'compose.lsrk').read_text()
    transfers=b''.join(v for v in vectors if v[0]==18)
    word=''.join('\\x%02x'%c for c in transfers)
    extra+=f'\n@export_abi\nfn test_ks_tree_composition() -> bool:\n\tfacets fuel\n\treturn ks_tt_compose_cases(b"{word}")\n'
    extra+="\n"+(here/"imports.lsrk").read_text()
    for tag,name in [(21,"props"),(22,"measure")]:
        word=''.join('\\x%02x'%c for c in imports[tag])
        extra+=f'\n@export_abi\nfn test_ks_tree_{name}() -> bool:\n\tfacets fuel\n\treturn ks_tt_{name}(b"{word}")\n'
    if part=="retained": return extra
    return text+"\n"+extra

def code(part=None):
    from focus import focus
    import re,runpy
    def source(files):
        return '\n'.join(re.sub('^from .* import .*$', '', (root/(p+'.lsrk')).read_text(), flags=re.M) for p in files)+'\n'
    base="vendor/base/snapshot/007/"
    body=source([base+"text",base+"libm/integral","types","shared/records","shared/environment","shared/color","shared/props","words","ratio"]+["vendor/num/"+n for n in ["records","decimal","writer","lib","digits","text","utf8"]])
    if (here/"provider.py").is_file():body+=runpy.run_path(str(here/"provider.py"))["providers"](source)
    paths=(here.parent/'SOURCES.txt').read_text().splitlines()
    if part=="base": paths=paths[:paths.index('projection.lsrk')]
    if part!="base":
        from schema import provider as schema
        prior=Path.cwd()
        try:
            os.chdir(root)
            body+=schema()
            for group in ("roles","effects","properties_text","lengths"):
                body+=runpy.run_path(str(root/group/"oracle/provider.py"))["providers"](source)
        finally:
            os.chdir(prior)
        body+=source(["lengths/metrics","shared/linked/insets","shared/linked/projection"])
    main=source(["tree/"+p[:-5] for p in paths])
    result=focus(body+main,main,tests(part))
    if part=="retained":
        marker="\n// Test the retained cascade.\n"
        result=focus(result+marker,marker,tests(part))
    return result

if __name__=='__main__' and sys.argv[1:]==['--joined']:
    sys.argv.pop()
    import check as c, writers, json
    c.work.mkdir(parents=True,exist_ok=True)
    result=writers.mutation_pass(here,code(),tests(),c.run,c.laser,c.arms,c.work)
    result['commands']=c.stage['commands']
    (here.parent/'joined.json').write_text(json.dumps(result,indent=2)+'\n')
    print(result['tests'],len(result['refused']))
elif __name__=='__main__':
    path=Path(os.environ['KMUTATE_ROOT'])/'tree_replay.lsrk'
    part=sys.argv[1] if len(sys.argv)>1 else None
    path.write_text(code(part)+'\n'+tests(part))
    os.execv(os.environ['LASER'],[os.environ['LASER'],'test',str(path),'--json'])
