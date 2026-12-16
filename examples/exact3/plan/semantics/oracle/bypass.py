"""R9 negative controls, in the disposable adapter tree after positive runs."""
import json
import os
import re
import subprocess
from pathlib import Path

def check(tree, work, run):
    import methods
    checked=methods.check(tree,Path(os.environ['RUST_TREE']))
    binding=tree/'plan-semantics-k/lib.rs'
    original=binding.read_text()
    # Instrument only the public K bindings used by these two Rust files.
    modules=['lib','components','validation','diagnostics','edits','codec_k']
    calls='\n'.join((tree/'plan/src'/(m+'.rs')).read_text() for m in modules)
    names=set(re.findall(r'(?:ffi|k)::(plan_\w+)',calls))
    operation_skips={'plan_semantics_lookup':(2,3,5,6,7,8,11),
                     'plan_semantics_source':(0,1,2),
                     'plan_semantics_call':(0,1,2,3,4,6),
                     'plan_semantics_component_call':(1,2,3,4,5),
                     'plan_semantics_apply':(1,2,3,4),
                     'plan_semantics_catalog':(0,1),
                     'plan_semantics_data':(0,1)}
    selectors={'plan_semantics_catalog':'u32::from(list)','plan_semantics_data':'u32::from(all)'}
    skips=set(names)
    edited=original
    for name in sorted(names):
        pattern=r'pub fn '+name+r'\([^\n]*?\) -> Result<(\w+), LaserError> \{'
        def inject(m):
            value='false' if m[1]=='bool' else '0'
            if name in ('plan_is_portable_asset_path','plan_semantics_terminal'): value='true'
            if name=='plan_semantics_icon': value='u32::MAX'
            checks=''
            for tag in operation_skips.get(name,()):
                skip=f'{name}:{tag}'
                skips.add(skip)
                selector=selectors.get(name,'op')
                answer='1' if name=='plan_semantics_component_call' and tag==1 else value
                checks+=f'''
    if {selector}=={tag} && std::env::var("PLAN_OMIT").as_deref()==Ok("{skip}") {{
        eprintln!("omitted {skip}");
        return Ok({answer});
    }}'''
            return m[0]+checks+f'''
    if std::env::var("PLAN_OMIT").as_deref()==Ok("{name}") {{
        eprintln!("omitted {name}");
        return Ok({value});
    }}'''
        edited,count=re.subn(pattern,inject,edited)
        assert count==1,name
    # A Rust substitution can make a binding disappear from the scan.
    # Require every operation independently of the overlay text.
    required=set("""
        plan_account_field plan_fetch_parts plan_hatch_platform_bit
        plan_host_owned_source plan_is_account_source plan_is_css_family_name
        plan_is_portable_asset_path plan_owner_region plan_route_hold_slot
        plan_runner_owned_source plan_semantics_at plan_semantics_call
        plan_semantics_component_call plan_semantics_data plan_semantics_design
        plan_semantics_display plan_semantics_apply plan_semantics_catalog plan_semantics_icon
        plan_semantics_icon_debug plan_semantics_lookup plan_semantics_redecode
        plan_semantics_source
    """.split())
    assert required<=names,('missing K calls',sorted(required-names))
    import stock_controls
    lib=tree/'plan/src/lib.rs'
    base=lib.read_text()
    instrumented,edited=stock_controls.instrument(base,edited)
    try:
        binding.write_text(edited)
        lib.write_text(instrumented)
        examples=['probes','ids','replay_sources','replay_edits','replay_validate','replay_paths']
        options=[arg for name in examples for arg in ('--example',name)]
        log=run(3,'cargo','build','--offline','--locked','--message-format=json','-p','exact-plan',*options,cwd=tree)
        artifacts=[json.loads(s) for s in log.splitlines() if s.startswith('{')]
        bins={a['target']['name']:a['executable'] for a in artifacts
              if a.get('reason')=='compiler-artifact' and a.get('executable')}
        def launch(example, skip):
            return subprocess.run([bins[example]],cwd=work,capture_output=True,env=dict(os.environ,PLAN_OMIT=skip))
        baseline={}
        for example in examples:
            good=launch(example,'')
            assert good.returncode==0,(example,good.stderr[-512:])
            baseline[example]=good.stdout
        refused=stock_controls.check(bins['probes'],work,baseline['probes'])
        for name in sorted(skips):
            for example in examples:
                bad=launch(example,name)
                if ('omitted '+name+'\n').encode() not in bad.stderr: continue
                if bad.returncode or bad.stdout!=baseline[example]:
                    refused[name]=dict(driver=example,exit=bad.returncode,output_changed=bad.stdout!=baseline[example])
                    break
            assert name in refused,('unobserved bypass',name)
        # Reproduce the audit's two exact public API substitutions too.
        for file,method,answer,case in (
            ('components','validate_components','Ok(())','component_slot_cycles_and_deep_def_chains_fail_closed_without_hang_or_overflow'),
            ('lib','is_portable_asset_path','true','font_sources_are_portable_local_relative_paths')):
            path=tree/'plan/src'/(file+'.rs')
            before=path.read_text()
            start=before.index('{',before.index('fn '+method+'('))+1
            path.write_text(before[:start]+'\n        return '+answer+';\n'+before[start:])
            try:
                cmd=['cargo','test','--offline','--locked','-p','exact-plan',case]
                p=subprocess.run(cmd,cwd=tree,capture_output=True,text=True)
                assert p.returncode and case+' ... FAILED' in p.stdout,(case,p.stdout[-500:],p.stderr[-500:])
                refused[method]=dict(command=' '.join(cmd),exit=p.returncode,failed=case)
            finally:
                path.write_text(before)
        return checked,refused
    finally:
        binding.write_text(original)
        lib.write_text(base)
