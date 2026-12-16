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
                expected.update(('gn_fixture','gn_fixture_next','gn_register'))
                if name.startswith('wharf'):expected.add('gn_wharf_key')
                if gated:expected.add('gn_bundle')
                assert run.stdout.strip(),(name,run.stderr)
            assert (run.returncode!=0)==(refused or name=='live-atlas'),(name,run.returncode,run.stderr)
            assert expected<=hits,(name,expected-hits)
            results[name]=dict(command=' '.join(['$ISOLATED/'+name,*args]),exit=run.returncode,
                entries=sorted(hits),output=(run.stderr if run.returncode else run.stdout).strip())
            print('example',name,run.returncode,sorted(hits & {'gn_gate','gn_register','gn_editor','gn_fixture'}),flush=True)
            if not gated or refused or name=='live-atlas':
                continue
            # A directory is present but cannot be read as a shader bundle.
            # An empty key table takes Wharf past the decoder to the pin check.
            shader=root/(name.split('-')[0]+'.shaders')
            for fault in (['directory','pin'] if name=='wharf-metal' else ['directory']):
                subtrace=root/fault
                subtrace.mkdir()
                if fault=='directory':
                    shader.mkdir()
                    wanted='gn_bundle_error'
                else:
                    shader.rmdir()
                    shader.write_bytes(b'EXGSKEY1'+bytes(4)+b'unauthorized fixture')
                    wanted='gn_admit_bundle'
                bad=subprocess.run([str(copy),*args],text=True,env=dict(env,GN_TRACE=str(subtrace)),
                    cwd=root,capture_output=True)
                entered={p.name for p in subtrace.glob('gn_*')}
                assert bad.returncode==1 and {wanted,'gn_bundle','gn_fixture_next'}<=entered,(name,entered,bad.stderr)
                if fault=='pin':
                    assert 'Wharf has no Metal manifest pin' in bad.stderr or 'manifest differs' in bad.stderr,bad.stderr
                else:
                    assert 'is there and was not read' in bad.stderr and shader.name in bad.stderr,bad.stderr
                results[name+'-'+fault]=dict(command=' '.join(['$ISOLATED/'+name,*args]),
                    fixture=shader.name,exit=bad.returncode,entries=sorted(entered),
                    output=bad.stderr.strip().replace(str(root.resolve()),'$ISOLATED').replace(str(root),'$ISOLATED'))
                print('example',name,fault,bad.returncode,wanted,flush=True)
    return results
