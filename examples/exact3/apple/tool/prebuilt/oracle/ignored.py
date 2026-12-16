"""Use the linked executables in scratch. No test here opens a simulator."""
import json, os, re, subprocess
from pathlib import Path

def private_env(w):
    home=w/'sdk-home'
    home.mkdir(exist_ok=True)
    return dict(os.environ, HOME=str(home), CFFIXED_USER_HOME=str(home), XDG_CACHE_HOME=str(home/'cache'),
        RUSTUP_HOME=os.environ.get('RUSTUP_HOME',str(Path.home()/'.rustup')),
        CARGO_HOME=os.environ.get('CARGO_HOME',str(Path.home()/'.cargo')),
        EXACT_APPLE_CATALOGUE_CACHE=str(home/'catalogue'),
        CLANG_MODULE_CACHE_PATH=str(home/'clang'), XCRUN_NO_CACHE='1')

def execute(w,tree,name,binary,cases):
    assert (tree/'.prebuilt-copy').is_file()
    assert not (tree/'apple/development/Input.swift').is_symlink()
    args=['--ignored','--test-threads=1','--exact']+cases
    log=w/(name+'.log')
    with log.open('w') as f:
        code=subprocess.call([binary]+args,cwd=tree/'apple/tool',env=private_env(w),stdout=f,stderr=subprocess.STDOUT)
    text=log.read_text()
    counts=re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored;',text)
    passed,failed,ignored=map(int,counts[-1]) if counts else (0,0,0)
    result=dict(command='$LINKED_'+name.upper().replace('-','_')+' '+' '.join(args),
        exit=code if passed+failed==len(cases) else 1,passed=passed,failed=failed,ignored=ignored)
    if result['exit']:
        result['output']=text[-5000:].replace(str(tree),'$TREE').replace(str(w),'$WORK')
    return result

def sdk(w,tree,rebuild=False):
    binary=re.findall(r'Running unittests src/lib.rs \(([^)]+)\)',(w/'focused.log').read_text())[-1]
    cases=['prebuilt_input_change_rebuilds_and_corruption_is_refused'] if rebuild else [
        'prebuilt_key_uses_resolved_tools_and_compiler_flags','resident_key_tracks_layout_and_device_recipe_files',
        'swift_tool_calls_use_the_rows_module_cache']
    return execute(w,tree,'rebuild' if rebuild else 'sdk-probes',binary,
        ['build::prebuilt::tests::'+case for case in cases])

def specimen(w,tree,target):
    binary=re.findall(r'Running tests/'+target+r'\.rs \(([^)]+)\)',(w/'resident.log').read_text())[-1]
    case={'resident':'resident_development_bytes','resident_sources':'prebuilt_apps_share_code_and_refresh_their_plan'}[target]
    result=execute(w,tree,'specimen-'+target,binary,[case])
    if target=='resident' and not result['exit']:
        result['bytes']=sizes(tree)
    return result

def sizes(tree):
    data=json.loads((tree/'target/ioshost-development-bytes.json').read_text())
    result={k:{} for k in ['release','development','added']}
    for key in ['bundle_bytes','executable_bytes']:
        for flavor in ['release','development']:
            result[flavor][key]=data[flavor][key]
        result['added'][key]=data['added_'+key]
        assert result['added'][key]==result['development'][key]-result['release'][key]
    return result
