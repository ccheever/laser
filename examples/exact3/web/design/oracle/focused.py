"""Fixed vectors for the eight earlier implementations, in isolated workers."""
import json, os, re, subprocess, sys, tempfile

with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as folder:
    os.environ['TMPDIR']=folder
    from stage import root,stage,work
    from replay import cases
    target=sys.argv[1]
    modules={target}
    if target in ('errors','policy','verdict'): modules.add('retained')
    src=stage([p.name for p in root.glob('*.lsrk') if p.stem not in modules])
    if target=='policy':
        src='from "text.lsrk" import base_validate\n'+src
        edges=(root/'oracle/boundaries.lsrk').read_text()
        src+=edges[edges.index('pub fn test_web_design_table'):]
    for name in (target,'audit_'+target):
        file=root/'oracle'/(name+'.lsrk')
        if file.exists(): src+='\n'+file.read_text()
    tags={'retained':('region_',),'policy':('table_bad_','absent_','shape_'),'verdict':('key_',)}
    if target in tags:
        src+='\n'+'\n'.join(c for c in cases() if any(c.startswith('pub fn test_web_design_'+prefix) for prefix in tags[target]))
    names=re.findall(r'^pub fn (test_web_design_\w+)\(',src,re.M)
    assert names
    (work/'fast.lsrk').write_text(src)
    proc=subprocess.run([os.environ['LASER'],'test','fast.lsrk','--json'],cwd=work,capture_output=True,text=True)
    if proc.returncode: sys.exit(proc.stdout[:800]+proc.stderr[:800])
    data=json.loads(proc.stdout)
    entry,=data['entries']
    assert data['ok'] and entry['status']=='complete' and not data['entry_errors']
    assert sorted(names)==sorted(t['name'] for t in entry['tests'] if t['status']=='passed')
