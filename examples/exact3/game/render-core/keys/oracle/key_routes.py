"""Require positive witnesses for every ABI entry referenced by the key facade."""
import json
import os
from pathlib import Path
import re

# Change a successful binding answer without changing its success status.
# These substitutions affect only the instrumented integration rlib.
changes = {
    'rc_assemble': 'if dst.is_empty() {out_ret=1;}',
    'rc_bundle_begin': 'out_ret=0;',
    'rc_bundle_end': 'out_ret=0;',
    'rc_bundle_row': 'out_ret=0;',
    'rc_key_check': 'out_ret=1;',
    'rc_keys_diagnostic': 'out_ret=0;',
    'rc_next_token': 'out_ret=u64::MAX;',
    'rc_scope': 'out_ret=u64::MAX;',
    'rc_shader_keys_key': 'out_ret=0;',
    'rc_shader_line': 'out_ret=u64::MAX;',
    'rc_shader_snippet_module': 'out_ret=2;',
    'rc_snippet_pack': 'out_ret=2;',
    'rc_snippet_blend': 'out_ret=false;',
    'rc_table_builder_merge': 'out_ret=u64::MAX;',
    'rc_text_digest': 'out_ret=0;',
    'rc_text_key': 'out_ret=false;',
    'rc_keys_snapshot': 'out_ret=false;',
    'rc_prepare_keys': 'out_ret=false;',
    'rc_key_registration': 'out_ret=1;',
    'rc_key_commit': 'out_ret=false;',
    'rc_record_selections': 'out_ret=false;',
    'rc_registration_has': 'if field==0 {out_ret=!out_ret;}',
    'rc_selected_words': 'out_ret=0;',
    'rc_shader_origin': 'out_ret=-1;',
    'rc_renderer_prepare_shader_keys': 'out_ret=u64::MAX;',
    'rc_renderer_commit_shader_keys': 'out_ret=false;',
    'rc_bundle_append': 'out_ret=0;',
}

def facade(run, work, tree, label, env):
    """Use Cargo's own file list, including the external generated K rlib."""
    game=tree/'game'
    output=run('cargo','build','--offline','--locked','--message-format=json',
               '-p','exact-game-render-core',cwd=game,env=env)
    artifacts=[json.loads(line) for line in output.splitlines() if line.startswith('{')]
    files={entry['target']['name']:p for entry in artifacts
           for p in entry.get('filenames',[]) if p.endswith(('.rlib','.dylib','.so'))}
    flags=['-Ldependency='+str(d) for d in sorted({Path(f).parent for f in files.values()})]
    for name in ('exact_game_render_core','exact_game_core'):
        flags+=['--extern',name+'='+files[name]]
    if label=='joined':
        flags+=['-L'+str(Path(env['CARGO_TARGET_DIR']).parent/'rc-ffi')]
    exe=work/('facade-'+label)
    run('rustc','--edition=2021',Path(__file__).with_name('facade.rs'),*flags,'-o',exe,cwd=game,env=env)
    return exe,run(exe,cwd=game,env=env)


def witnesses(run,work,tree,log,expected):
    src=tree/'game/render-core/src'
    required=set()
    for name in ('keys','keyed','snippet','shader','baked'):
        required.update(re.findall(r'::(rc_\w+)\(', (src/(name+'.rs')).read_text()))
    assert required == changes.keys(), required ^ changes.keys()
    entries={}
    altered={}
    for test,package,filters in [
            ('suite','render-core',['keys::','key_refusals::','track_text::','hostless::','pixel::','passes::attachments::pixel_clear_']),
            ('screen_hud','2d',[])]:
        exe=re.search(r'Running tests/'+test+r'\.rs \((.*)\)',log)[1]
        cwd=tree/'game'/package
        trace=run(exe,*filters,'--test-threads=1','--show-output',cwd=cwd,
                  label=test+'-trace.log',env=dict(os.environ,RC_CHECK_CALL='trace'))
        if test=='suite':
            conflict='key_refusals::a_table_refuses_one_selection_with_two_keys'
            assert 'test '+conflict+' ... ok' in trace
            for name in ('rc_selected_words','rc_registration_has'):
                altered[name]=(conflict,cwd,[exe,'--exact',conflict,'--test-threads=1'])
        passed=set(re.findall(r'^test ([\w:]+) \.\.\. ok$',trace,re.M))
        for case,body in re.findall(r'^---- ([\w:]+) stdout ----\n(.*?)(?=^---- |^successes:|\Z)',trace,re.M|re.S):
            if case not in passed: continue
            for name in required.intersection(re.findall(r'ENTERED (rc_\w+)',body)):
                entries.setdefault(name,(case,cwd,[exe,'--exact',case,'--test-threads=1']))
    exe,actual=facade(run,work,tree,'joined',os.environ.copy())
    assert actual == expected, (actual,expected)
    trace=run(exe,cwd=tree/'game',env=dict(os.environ,RC_CHECK_CALL='trace'))
    calls=set(re.findall(r'ENTERED (rc_\w+)',trace))
    for name in ('rc_shader_origin','rc_scope','rc_shader_snippet_module','rc_snippet_pack','rc_snippet_blend'):
        assert name in calls, name
        entries.setdefault(name,('facade.rs',tree/'game',[exe]))
    assert entries.keys()==required, sorted(required-entries.keys())
    for name,(case,cwd,cmd) in sorted(entries.items()):
        run(*cmd,cwd=cwd,label='skip-'+name+'.log',fault=name,env=dict(os.environ,RC_CHECK_CALL=name))
    print('Bypasses rejected',len(entries),flush=True)
    for name in sorted(changes):
        case,cwd,cmd=altered.setdefault(name,entries[name])
        run(*cmd,cwd=cwd,label='replace-'+name+'.log',fault='replace_'+name,
            env=dict(os.environ,RC_CHECK_CALL='replace_'+name))
    print('Wrong successful results rejected',len(altered),flush=True)
    return ({name:entries[name][0] for name in sorted(entries)},
            {name:altered[name][0] for name in sorted(altered)})
