from pathlib import Path
import sys,os
root=Path(__file__).resolve().parents[2]
here=Path(__file__).resolve().parent
sys.path.insert(0,str(root/'oracle'))

def tests(core=None):
    vectors=[bytes.fromhex(line.split()[1]) for line in (here/'vectors.txt').read_text().splitlines() if line.startswith("rows ")]
    text=(here/'replay.lsrk').read_text()
    for i in range(0,len(vectors),24):
        raw=b''.join(vectors[i:i+24])
        word=''.join('\\x%02x'%c for c in raw)
        text+=f'\n@export_abi\nfn test_ks_rows_{i}() -> bool:\n\tfacets fuel\n\treturn ks_replay_rows(b"{word}")\n'
    if not core:
        text+=(here/'extended.lsrk').read_text()
        extra=[bytes.fromhex(line.split()[1]) for line in (here/'vectors.txt').read_text().splitlines() if line.startswith("extended ")]
        for i in range(0,len(extra),12):
            word=''.join('\\x%02x'%c for c in b''.join(extra[i:i+12]))
            text+=f'\n@export_abi\nfn test_ks_extra_{i}() -> bool:\n\tfacets fuel\n\treturn ks_rt_extra(b"{word}")\n'
    if core is None: text+=(here/"dispatch_tests.lsrk").read_text()
    return text

def code(core=None):
    from focus import focus
    import re,runpy
    def source(files):
        return '\n'.join(re.sub('^from .* import .*$', '', (root/(p+'.lsrk')).read_text(), flags=re.M) for p in files)+'\n'
    base="vendor/base/snapshot/007/"
    body=source([base+"text",base+"libm/integral","types","words","ratio"]+["vendor/num/"+n for n in ["records","decimal","writer","lib","digits","text","utf8"]])
    from schema import provider as schema
    body+=schema()+source(["shapes/corner","style_viewport","calc/value","wire/row_json","lengths/relative","environment/cells","shared/props"])
    if (here/"provider.py").is_file():body+=runpy.run_path(str(here/"provider.py"))["providers"](source)
    files=(here.parent/"SOURCES.txt").read_text().splitlines()
    if not core:
        body+=source(["position_try","calc/syntax","environment/env","environment/names","environment/browser","grid/names","lengths/metrics","shared/color","calc/dimension","shared/linked/dimension","shared/linked/value"])
        body+=runpy.run_path(str(root/"shapes/oracle/provider.py"))["providers"](source)
        body+=source(["colors/color_parse"])
    if core is False: files=files[:8]
    if core is None: files=files[:9]
    main=source(["rows/"+p[:-5] for p in (files[:5] if core else files)])
    return focus(body+main,main,tests(core))

if __name__=='__main__' and sys.argv[1:]==['--joined']:
    sys.argv.pop()
    import check as c, writers, json
    c.work.mkdir(parents=True,exist_ok=True)
    import csv,link,faults,shared_cases,dispatch,results
    prod=link.production(c,c.stage)
    path=c.work/"rows_joined.lsrk"
    path.write_text(link.fixtures(c,prod))
    control=json.loads(c.run(c.laser,"test",path,"--json"))
    assert control["ok"] and control["arms"]==c.arms and control["passed"]>0
    refused=[key for core in (True,False) for key in faults.check(core)["refused"]]
    with (here/"mutations.tsv").open() as stream:
        assert refused==[name for name,a,b in csv.reader(stream,delimiter="\t")]
    files=(here.parent/"SOURCES.txt").read_text().splitlines()
    link.previous(files[:8])
    extra={}
    for file in files[8:]:
        key=Path(file).stem
        if key=="dispatch":
            dispatch.sweep()
            parts,fixture=dispatch.inputs()
            source=(here.parent/file).read_text().join(parts)
        else:
            shared_cases.sweep(c,prod,key)
            source,fixture,_=shared_cases.cases(c,prod,key)
        extra[key]=writers.mutation_pass(here/key,source,fixture,c.run,c.laser,c.arms,c.work)
    result=dict(tests=control['passed'],arms=c.arms,refused=refused,
                providers=extra,sweeps=results.totals(files))
    result['commands']=c.stage['commands']
    (here.parent/'joined.json').write_text(json.dumps(result,indent=2)+'\n')
    print(result['tests'],len(result['refused']))
elif __name__=='__main__':
    path=Path(os.environ['KMUTATE_ROOT'])/'rows_replay.lsrk'
    path.write_text(code()+'\n'+tests())
    os.execv(os.environ['LASER'],[os.environ['LASER'],'test',str(path),'--json'])
