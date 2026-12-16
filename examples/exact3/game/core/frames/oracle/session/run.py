"""Stage the lead's providers in scratch and drive the Frames session tests."""
from pathlib import Path
import json, os, re, subprocess as sp, sys, tempfile

here=Path(__file__).resolve().parent
home=here.parents[1]
core=Path(os.environ.get('FRAMES_CORE',home.parent))
base=core/'oracle/base'
laser=os.environ['LASER']

def vector(part,src,prefix=''):
    for marker,suffix in [('INPUT','-input'),('EXPECTED','')]:
        words=(base/(part+suffix+'.txt')).read_text().split()
        raw=b''.join(int(n).to_bytes(8,'little') for n in words)
        src=src.replace(prefix+marker,'b"'+''.join('\\x%02x'%x for x in raw)+'"')
    return src if prefix else src+'\n'+(here/'word.lsrk').read_text()

def stage(name):
    if name=='pending_owner':
        sys.path.insert(0,str(here.parent/'adapter'))
        from notices import source
        return source()+'\n'+vector('breaks',(here/'pending_owner.lsrk').read_text())
    if name=='publication':
        for provider in ('projection_provider','shape'):
            sp.run([sys.executable,'-B',base/(provider+'.py'),core],check=True)
        for part in ('held','projection'):
            Path(part+'.lsrk').write_bytes((core/'shared'/(part+'.lsrk')).read_bytes())
        Path(name+'.lsrk').write_bytes((home/(name+'.lsrk')).read_bytes())
        return vector('held',vector('projection',(here/(name+'.lsrk')).read_text(),'PROJ_'))
    for part in ('recording','breaks'):
        sp.run([sys.executable,'-B',base/(part+'_provider.py'),core],check=True)
        Path(part+'.lsrk').write_bytes((core/'shared'/(part+'.lsrk')).read_bytes())
    # Export Frames' private helpers only inside this separate test graph.
    types=(core/'types.lsrk').read_text()
    records=[re.search('^record '+n+r':\n(?:\t.*\n)+',types,re.M).group() for n in ('GcHandle','GcSettings','GcPresentReport')]
    parts=records+[(home/'driver.lsrk').read_text(),(home/'scopes.lsrk').read_text()]
    body='\n'.join(parts).replace('@export_abi\n','')
    body=re.sub('^(record |fn gc_frames_(?:begin|new|record)\\()',r'pub \1',body,flags=re.M)
    # Both generators expose GcEntity. Use one canonical definition
    # and keep the original Frames slot helper in that provider.
    common=Path('read_ops.lsrk')
    entity,slot=Path('break_ops.lsrk').read_text().split('pub fn gc_frames_break_slot')
    assert common.read_text().startswith(entity)
    common.write_text(common.read_text()+'\npub fn gc_frames_break_slot'+slot+'\n'+body)
    breaks=Path('breaks.lsrk')
    breaks.write_text(breaks.read_text().replace('"break_ops.lsrk"','"read_ops.lsrk"'))
    Path(name+'.lsrk').write_bytes((home/(name+'.lsrk')).read_bytes())
    data=bytes(map(int,(here.parent/'outside.txt').read_text().split()))
    return vector('recording',(here/(name+'.lsrk')).read_text()).replace('OUTSIDE','b"'+''.join('\\x%02x'%x for x in data)+'"')

def replay(src,fast):
    n=src.count('pub fn test_gc_frames_')
    Path('tests.lsrk').write_text(src)
    if not fast:
        report=json.loads(sp.check_output([laser,'test','tests.lsrk','--json','--native-timeout-ms','3600000']))
        Path('tests.json').write_text(json.dumps(report,indent=2))
        assert report['ok'] and report['test_report_version']==2
        entry,=report['entries']
        assert entry['path']=='tests.lsrk' and entry['status']=='complete'
        assert len(entry['tests'])==n>0 and all(t['status']=='passed' for t in entry['tests'])
        print(n,'three-arm session tests passed',flush=True)
    Path('wasm.lsrk').write_text(src.replace('pub fn test_gc_', '@export_abi\npub fn test_gc_'))
    sp.run([laser,'build','wasm.lsrk','--target=wasm32','--dev' if fast else '--release','--lean','-o','tests.wasm'],check=True)
    sp.run(['node',here.parent/'wasm.mjs',str(n)],check=True)

def pressure(name,src,fast):
    # A second build simulates provider refusal in scratch. The successful
    # run above always uses the unmodified operations.
    if name=='publication':
        path=Path('projection.lsrk')
        original=path.read_text()
        guard='if not gc_projection_grow(edit cells: dst, need: src.len)'
        assert original.count(guard)==1
        path.write_text(original.replace(guard,'if src.len>0 or not gc_projection_grow(edit cells: dst, need: src.len)'))
        try:
            replay((here/'short_projection.lsrk').read_text(),fast)
        finally:
            path.write_text(original)
    if name=='pending_owner':
        guard='if i<rows.len: rows[i]=entity'
        entry=src.split('fn gc_frames_notices(')[0]
        assert entry.count(guard)==1
        entry=entry.replace(guard,'if entity.generation==99: return false\n\t'+guard)
        replay(entry+(here/'short_owner.lsrk').read_text(),fast)


if __name__=='__main__':
    os.chdir(tempfile.mkdtemp(prefix='frames-session.'))
    subject=sys.argv[1]
    fast=bool(os.environ.get('KMUTATE_ROOT'))
    src=stage(subject)
    replay(src,fast)
    pressure(subject,src,fast)
