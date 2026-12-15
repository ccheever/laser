"""Run the same public API comparison with each K entry skipped in isolation."""
import os
import re
import shutil
import subprocess

def check(ws, generator, run, flags):
    out=ws.OUT
    reference=run(generator('bypass'))
    work=ws.mirror('bypass-work')
    src=work/'layout/api/src'
    shutil.copytree(out/'adapter/layout/api/src',src,dirs_exist_ok=True)
    calls={
        'la_lengths_parse': ('percentage.rs', 'value.as_bytes(),&mut d', '0'),
        'la_lengths_probe': ('lengths_bridge.rs', 'src, &mut dst', 'dst.len() as u32'),
    }
    observed={name for path in src.rglob('*.rs')
              for name in re.findall(r'lengths_k::(\w+)\(',path.read_text())}
    assert observed==set(calls), observed
    for name,(file,args,zero) in calls.items():
        path=src/file
        text=path.read_text()
        call=f'lengths_k::{name}({args}).unwrap()'
        assert text.count(call)==1, name
        # Leave the zero-initialized output untouched. Report a full buffer
        # for probe, so decoding can complete and expose the wrong value.
        stub=f'''(if std::env::var("LENGTHS_SKIP").as_deref()==Ok("{name}") {{
            eprintln!("skipped {name}");
            {zero}
        }} else {{ {call} }})'''
        path.write_text(text.replace(call,stub))
    exe=generator('bypass',work,env={**os.environ,**flags},
                  flags=('--target-dir',out/'target-bypass'),link=[f'-Ldependency={out}'])
    results={}
    for name in ['',*calls]:
        proc=subprocess.run([exe],env={**os.environ,'LENGTHS_SKIP':name},
                            check=True,capture_output=True)
        if not name:
            assert proc.stdout==reference and not proc.stderr
            continue
        assert proc.stderr.decode().strip()==f'skipped {name}'
        assert proc.stdout!=reference, f'K bypass survived at {name}'
        results[name]=proc.stdout.decode().strip()
        print('refused adapter bypass',name,flush=True)
    return dict(stock=reference.decode().strip(),control_matched=True,
                skipped_outputs=results,refused=len(results))
