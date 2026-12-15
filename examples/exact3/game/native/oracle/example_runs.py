"""Trace the real native examples individually without opening interactive windows."""
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

def examples(target):
    results={}
    for name in ('drift','lantern-field','wharf','drift-metal','drift-vulkan','wharf-metal','wharf-vulkan','live-atlas'):
        exe=target/'debug/examples'/name
        assert exe.is_file(),exe
        with tempfile.TemporaryDirectory(dir=target,prefix='native_sample_') as temp:
            root=Path(temp)
            copy=root/name
            shutil.copy2(exe,copy)
            trace=root/'trace'
            trace.mkdir()
            env=dict(os.environ,TMPDIR=temp,GN_TRACE=str(trace))
            args=['--held','--ticks','1','--hash'] if name!='live-atlas' else ['--check-window']
            run=subprocess.run([str(copy),*args],text=True,env=env,cwd=root,capture_output=True)
            gated=name.endswith(('-metal','-vulkan')) or name=='live-atlas'
            refused=(name.endswith('-vulkan') and sys.platform!='linux') or (name.endswith('-metal') and sys.platform!='darwin')
            hits={p.name for p in trace.glob('gn_*')}
            expected=set()
            if gated:expected.add('gn_gate')
            if name=='live-atlas':
                if sys.platform=='darwin':
                    expected.update(('gn_editor','gn_bundle'))
                    assert 'missing live-atlas.shaders' in run.stderr,run.stderr
                else: assert 'editor runs on macOS' in run.stderr,run.stderr
            elif refused:
                assert 'fix: run --example '+name.split('-')[0] in run.stderr,run.stderr
            else:
                expected.update(('gn_fixture','gn_fixture_next'))
                if name.startswith('wharf'):expected.add('gn_wharf_key')
                if gated:expected.add('gn_bundle')
                assert run.stdout.strip(),(name,run.stderr)
            assert (run.returncode!=0)==(refused or name=='live-atlas'),(name,run.returncode,run.stderr)
            assert expected<=hits,(name,expected-hits)
            results[name]=dict(command=' '.join(['$ISOLATED/'+name,*args]),exit=run.returncode,
                entries=sorted(hits),output=(run.stderr if run.returncode else run.stdout).strip())
            print('example',name,run.returncode,sorted(hits & {'gn_gate','gn_register','gn_editor','gn_fixture'}),flush=True)
    return results
