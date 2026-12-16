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
        text+=f'\n@export_abi\nfn test_ks_lengths_{i}() -> bool:\n\tfacets fuel\n\treturn ks_replay_lengths(b"{word}")\n'
    return text

def code(full=False):
    from focus import focus
    import re,runpy
    def source(files):
        return '\n'.join(re.sub('^from .* import .*$', '', (root/(p+'.lsrk')).read_text(), flags=re.M) for p in files)+'\n'
    base="vendor/base/snapshot/007/"
    body=source([base+"text",base+"libm/integral","types","words","ratio","style_viewport","position_try"]+["vendor/num/"+n for n in ["records","decimal","writer","lib","digits","text","utf8"]])
    body+=runpy.run_path(str(root/"shapes/oracle/provider.py"))["providers"](source)
    from schema import provider as schema
    body+=schema()
    for group in ("roles","effects","properties_text","lengths"):
        body+=runpy.run_path(str(root/group/"oracle/provider.py"))["providers"](source)
    body+=source(['properties_text/props','environment/cells']+['svg/'+p[:-5] for p in (root/'svg/SOURCES.txt').read_text().splitlines()])
    main=source(["lengths/"+p[:-5] for p in (here.parent/'SOURCES.txt').read_text().splitlines()])
    body+=source(['shared/linked/relative','shared/linked/scale','shared/linked/theme','shared/linked/resolve',
                  'shared/linked/value','shared/linked/dimension','shared/linked/insets',
                  'shared/linked/projection','shared/linked/calculation','shared/linked/variables',
                  'shared/linked/grammar_ops','shared/linked/box_controls','shared/linked/family',
                  'shared/linked/paint','roles/role','shapes/corner','shared/color','shared/records','shared/environment',
                  'shared/props','shared/comparison','environment/env',base+'radix','vendor/kernel/schema/build/scale'])
    calc=source(['calc/'+p[:-5] for p in (root/'calc/SOURCES.txt').read_text().splitlines()])
    body+=calc
    extra=''
    if full:
        from focus import decl
        extra=' '.join(m[1] for m in decl.finditer(calc) if m[0].startswith('@export_abi'))
    return focus(body+main,main,tests()+extra+' ks_style_props_pixels ks_relative_copy ks_relative_equal ks_style_props_set_resolved')

if __name__=='__main__' and sys.argv[1:]==['--joined']:
    sys.argv.pop()
    import check as c, writers, json
    c.work.mkdir(parents=True,exist_ok=True)
    extra=''.join('\n'+p.read_text() for p in sorted((here/'cases').glob('*.lsrk')))
    result=writers.mutation_pass(here,code(),tests()+extra,c.run,c.laser,c.arms,c.work)
    result['commands']=c.stage['commands']
    (here.parent/'joined.json').write_text(json.dumps(result,indent=2)+'\n')
    print(result['tests'],len(result['refused']))
elif __name__=='__main__':
    path=Path(os.environ['KMUTATE_ROOT'])/'lengths_replay.lsrk'
    path.write_text(code()+'\n'+tests())
    os.execv(os.environ['LASER'],[os.environ['LASER'],'test',str(path),'--json'])
