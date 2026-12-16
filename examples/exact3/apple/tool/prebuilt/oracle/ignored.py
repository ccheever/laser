"""Invoke only SDK queries and key probes. Use the exact linked test executable."""
import os, re, subprocess
from pathlib import Path

def sdk(w,tree):
    binary=re.findall(r'Running unittests src/lib.rs \(([^)]+)\)',(w/'focused.log').read_text())[-1]
    home=w/'sdk-home'
    home.mkdir(exist_ok=True)
    env=dict(os.environ, HOME=str(home), CFFIXED_USER_HOME=str(home), XDG_CACHE_HOME=str(home/'cache'),
        RUSTUP_HOME=os.environ.get('RUSTUP_HOME',str(Path.home()/'.rustup')),
        CARGO_HOME=os.environ.get('CARGO_HOME',str(Path.home()/'.cargo')),
        CLANG_MODULE_CACHE_PATH=str(home/'clang'), XCRUN_NO_CACHE='1')
    args=['--ignored','--test-threads=1','--exact']+['build::prebuilt::tests::'+name for name in [
        'prebuilt_key_uses_resolved_tools_and_compiler_flags','resident_key_tracks_layout_and_device_recipe_files',
        'swift_tool_calls_use_the_rows_module_cache']]
    proc=subprocess.run([binary]+args,cwd=tree/'apple/tool',env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    (w/'sdk-probes.log').write_text(proc.stdout)
    counts=re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored;',proc.stdout)
    passed,failed,ignored=map(int,counts[-1]) if counts else (0,0,0)
    result=dict(command='$LINKED_TEST '+' '.join(args),exit=proc.returncode if passed+failed==3 else 1,passed=passed,failed=failed,ignored=ignored)
    if result['exit']:
        result['output']=proc.stdout[-5000:].replace(str(tree),'$TREE').replace(str(w),'$WORK')
    return result
