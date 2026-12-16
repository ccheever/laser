"""Require positive witnesses for every ABI entry referenced by the key facade."""
import os
from pathlib import Path
import re

def witnesses(run,work,tree,log):
    src=tree/'game/render-core/src'
    required=set()
    for name in ('keys','keyed','snippet','shader','baked'):
        required.update(re.findall(r'::(rc_\w+)\(', (src/(name+'.rs')).read_text()))
    entries={}
    for test,package,filters in [
            ('suite','render-core',['keys::','key_refusals::','track_text::','hostless::','pixel::','passes::attachments::pixel_clear_']),
            ('screen_hud','2d',[])]:
        exe=re.search(r'Running tests/'+test+r'\.rs \((.*)\)',log)[1]
        cwd=tree/'game'/package
        trace=run(exe,*filters,'--test-threads=1','--show-output',cwd=cwd,
                  label=test+'-trace.log',env=dict(os.environ,RC_CHECK_CALL='trace'))
        passed=set(re.findall(r'^test ([\w:]+) \.\.\. ok$',trace,re.M))
        for case,body in re.findall(r'^---- ([\w:]+) stdout ----\n(.*?)(?=^---- |^successes:|\Z)',trace,re.M|re.S):
            if case not in passed: continue
            for name in required.intersection(re.findall(r'ENTERED (rc_\w+)',body)):
                entries.setdefault(name,(case,cwd,[exe,'--exact',case,'--test-threads=1']))
    # A diagnostic source query is absent from the ordinary render suite.
    # Use the lead's independent byte-vector consumer for this binding.
    if 'rc_shader_origin' not in entries:
        direct=Path(__file__).resolve().parents[2]/'oracle/adapter/direct.rs'
        exe=work/'direct'
        run('rustc','--edition=2021','-O',direct,'-Lnative='+str(work),'-lstatic=joined','-o',exe,
            cwd=tree/'game',env=dict(os.environ,OUT_DIR=str(work)))
        trace=run(exe,cwd=tree/'game',env=dict(os.environ,RC_CHECK_CALL='trace'))
        assert 'ENTERED rc_shader_origin' in trace
        entries['rc_shader_origin']=('direct.rs',tree/'game',[exe])
    assert entries.keys()==required, sorted(required-entries.keys())
    for name,(case,cwd,cmd) in sorted(entries.items()):
        run(*cmd,cwd=cwd,label='skip-'+name+'.log',fault=name,env=dict(os.environ,RC_CHECK_CALL=name))
    print('Bypasses rejected',len(entries),flush=True)
    return {name:entries[name][0] for name in sorted(entries)}
