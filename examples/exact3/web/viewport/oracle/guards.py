"""Publish real applications on the stock Rust workspace, then compare exact guards."""
import json,re,shlex,shutil,subprocess,tempfile
from pathlib import Path

# field, type, expression, whole-value read, packed comparison and string storage
CASES=[
    (0,'devicePixelRatio','number',None,[], ''),
    (2,'prefersReducedMotion','bool',None,[], ''),
    (2,'prefersReducedMotion','bool','== true',[2,4,2,1,0,0], ''),
    (2,'prefersReducedMotion','bool','== false',[2,4,2,0,0,1], ''),
    (1,'prefersColorScheme','string','== "dark"',[1,4,1,0,4,0], 'dark'),
    (7,'height','number','>= 640',[7,3,0,0,0x40840000,1], ''),
]

def publish(work,tree):
    for field,name,ty,condition,meta,text in CASES:
        with tempfile.TemporaryDirectory(dir=work) as tmp:
            app=Path(tmp)/'app'
            app.mkdir()
            shutil.copy(tree/'web/tests/fixtures/viewport/app.json',app)
            body='\x60${viewport.'+name+'}\x60' if not condition else f'(viewport.{name} {condition} ? "On" : "Off")'
            contract=f"""type Window = {{ {name}: {ty} }}
component App:
  resource viewport = exactViewport() as shape Window
  view:
    text {body}
"""
            (app/'app.contract').write_text(contract)
            out=Path(tmp)/'site'
            subprocess.run([work/'vp_control',app,out],check=True)
            html=(out/'index.html').read_text()
            guards=[s for s in re.findall('<script>.*?</script>',html,re.S) if 'exactViewportPending' in s]
            assert len(guards)==1,(name,condition)
            yield [14,1024|(1<<field),0 if meta else 1<<field,text,'',meta,{'Ok':guards[0]}]

def encode(rows):
    return ''.join(json.dumps(row,separators=(',',':'),ensure_ascii=True)+'\n' for row in rows)

def comparisons(work,tree,artifacts):
    src=tree/'web/src'
    def fragment(file,signature):
        s=(src/file).read_text()
        a=s.index(signature)
        return s[a:s.index('\n}',a)+2]
    code='mod sanitize {\n'+fragment('sanitize.rs','pub fn escape_inline_script(')+'\n}\n'
    code+='mod reference {\nuse super::Constant;\ntype Checked<T>=Result<T,String>;\n'
    code+=fragment('resource.rs','pub(crate) fn quote(')+'\n'
    code+=fragment('viewport_topology.rs','pub(super) fn viewport_comparison(')+'\n}\n'
    rs=work/'comparisons.rs'
    rs.write_text(code+Path('oracle/comparisons.rs').read_text()+Path('oracle/seams.rs').read_text())
    libraries={}
    paths=set()
    for msg in map(json.loads,artifacts.splitlines()):
        if msg.get('reason')!='compiler-artifact': continue
        for f in msg['filenames']:
            paths.add(Path(f).parent)
            if f.endswith('.rlib'): libraries[msg['target']['name']]=f
    args=['rustc','--edition=2021','-O',rs,'-L',work,'-lstatic=viewport','-o',work/'comparisons']
    for name in ('exact_plan','exact_plan_analysis','serde_json'):
        args+=['--extern',name+'='+libraries[name]]
    for path in sorted(paths): args+=['-L','dependency='+str(path)]
    subprocess.run(args,check=True)
    out=subprocess.check_output([work/'comparisons'],text=True).rstrip('\n').split('\n')
    total,refused,invalid,gated,visible,kept=map(int,out.pop().split())
    assert total>=1000000 and 0<refused<total and 0<invalid<total
    skips=['gate','arguments','literal','visibility','lists','containment','roots','walk','versions']
    for skip in skips:
        proc=subprocess.run([work/'comparisons',skip],text=True,capture_output=True)
        assert proc.returncode!=0 and skip+' case ' in proc.stderr,proc.stderr[-400:]
    assert 0<gated<total and 0<visible<total and 0<kept<total
    commands=[shlex.join(map(str,args)),str(work/'comparisons')]
    commands.extend(str(work/'comparisons')+' '+skip for skip in skips)
    # Use a stable work token even if the stock target is elsewhere.
    commands=[c.replace(str(tree.parent.parent),'$VP_STOCK_TARGET').replace(str(work),'$TMPDIR') for c in commands]
    return list(map(json.loads,out)),dict(cases=total,refused=refused,scalar_cases=total,
        invalid_scalars=invalid,actions=total,gated=gated,arguments=total,literal=total,visibility=total,visible=visible,
        lists=total,kept=kept,containment=total,roots=total,walk=total,versions=total,skips_refused=skips,seed=1879,commands=commands)

def check(work,tree,artifacts,save=False):
    guards=list(publish(work,tree))
    rows,counts=comparisons(work,tree,artifacts)
    for name,items in [('guards',guards),('comparisons',rows)]:
        dst=Path('oracle/'+name+'.jsonl')
        if save: dst.write_text(encode(items))
        assert dst.read_text()==encode(items),name
    return dict(guards=len(guards),comparisons=len(rows),generated=counts)
