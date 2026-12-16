from pathlib import Path
import sys,os
root=Path(__file__).resolve().parents[2]
here=Path(__file__).resolve().parent
sys.path.insert(0,str(root/'oracle'))

def reference(positive):
    rows=(here/'vectors.txt').read_text().splitlines()
    if positive:
        for record in (here/'positive-zero.txt').read_text().splitlines():
            index,raw=record.split()
            rows[int(index)]='properties_text '+raw
    return '\n'.join(rows)+'\n'

def tests():
    vectors=[bytes.fromhex(line.split()[1]) for line in (here/'vectors.txt').read_text().splitlines()]
    # Exercise both observed Rust max tie rules on every host.
    for record in (here/'positive-zero.txt').read_text().splitlines():
        index,raw=record.split()
        assert vectors[int(index)][:4]==bytes([5,0,0,0])
        vectors.append(bytes([15])+bytes.fromhex(raw)[1:])
    text=(here/'replay.lsrk').read_text()
    for i in range(0,len(vectors),24):
        raw=b''.join(vectors[i:i+24])
        word=''.join('\\x%02x'%c for c in raw)
        text+=f'\n@export_abi\nfn test_ks_properties_text_{i}() -> bool:\n\tfacets fuel\n\treturn ks_replay_properties_text(b"{word}")\n'
    return text

def code():
    from focus import focus
    import re,runpy
    def source(files):
        return '\n'.join(re.sub('^from .* import .*$', '', (root/(p+'.lsrk')).read_text(), flags=re.M) for p in files)+'\n'
    base="vendor/base/snapshot/007/"
    body=source([base+"text",base+"libm/integral","types","words","ratio","style_viewport"]+["vendor/num/"+n for n in ["records","decimal","writer","lib","digits","text","utf8"]])
    body+=runpy.run_path(str(root/"shapes/oracle/provider.py"))["providers"](source)
    from schema import provider as schema
    body+=schema()
    for group in ("roles","effects","properties_text","lengths"):
        body+=runpy.run_path(str(root/group/"oracle/provider.py"))["providers"](source)
    body+=source(['environment/cells','shared/linked/mono','shared/props','shared/linked/projection','shared/linked/font_rows','lengths/metrics','shared/linked/box_controls']+['svg/'+p[:-5] for p in (root/'svg/SOURCES.txt').read_text().splitlines()])
    main=source(["properties_text/"+p[:-5] for p in (here.parent/'SOURCES.txt').read_text().splitlines()])
    return focus(body+main,main,tests())

if __name__=='__main__' and sys.argv[1:]==['--joined']:
    sys.argv.pop()
    import check as c, faults, json
    c.work.mkdir(parents=True,exist_ok=True)
    body,fixture=code(),tests()
    path=c.work/'group_control.lsrk'
    path.write_text(body+'\n'+fixture)
    control=json.loads(c.run(c.laser,'test',path,'--json'))
    assert control['arms']==c.arms and control['passed'] and control['ok']
    refused=faults.check(here,body,fixture,c.run,c.laser,c.arms,c.work)
    result=dict(tests=control['passed'],arms=c.arms,refused=refused)
    result['commands']=c.stage['commands']
    (here.parent/'joined.json').write_text(json.dumps(result,indent=2)+'\n')
    print(result['tests'],len(result['refused']))
elif __name__=='__main__':
    path=Path(os.environ['KMUTATE_ROOT'])/'properties_text_replay.lsrk'
    path.write_text(code()+'\n'+tests())
    os.execv(os.environ['LASER'],[os.environ['LASER'],'test',str(path),'--json'])
