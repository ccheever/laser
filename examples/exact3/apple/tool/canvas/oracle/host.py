"""Run build-only opt-in cases with Xcode. Never boot or install devices."""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess


def detail(output,work):
    error=re.search(r'error\[E[0-9]+\].{0,160}',output)
    tail=output[-1100:] if error else output[-1800:]
    if error:
        tail=error[0]+'\n...\n'+tail
    return tail.replace(str(work.parent),'$CARGO_TARGET_DIR').replace(str(Path.home()),'$HOME')


def host(work):
    developer=os.environ['CANVAS_XCODE']
    tree=work/'workspace'
    env=dict(os.environ,DEVELOPER_DIR=developer,CARGO_NET_OFFLINE='true',
             CANVAS_ARCHIVE=str(work),CARGO_TARGET_DIR=str(work/'linked'))
    results=[]
    for index,target,name in [
        (2,'resident_canvas','canvas_admission_names_both_argument_counts'),
        (3,'exact_session_ios','resident_tests::replacement_compile_refusal_leaves_no_output'),
        (1,'canvas_registry','standalone_canvas_registry_links_list_window_and_seek_by_use'),
        (1,'canvas_2d','resident_catalogue_requires_registered_drawers'),
        (2,'resident_canvas','canvas_hidden_projection_is_recorded_for_the_plan_that_uses_it'),
    ]:
        log=(work/f'linked-{index}.log').read_text()
        binary,=[Path(p) for p in re.findall(r'^\s*Running .*? \((.*)\)$',log,re.M)
                 if Path(p).name.startswith(target+'-')]
        assert binary.resolve().is_relative_to(work/'linked')
        args=['--exact',name]+(['--ignored'] if index!=3 else [])
        print('Running',target,*args,flush=True)
        cwd=tree/('session/ios' if index in [2,3] else 'apple/tool')
        path=work/f'opt-in-{len(results)}.log'
        with path.open('w') as f:
            status=subprocess.run([binary,*args],cwd=cwd,env=env,stdout=f,
                                  stderr=subprocess.STDOUT).returncode
        output=path.read_text()
        ok=status==0 and '1 passed; 0 failed; 0 ignored' in output
        row=dict(target=target,args=args,exit=status,passed=ok,
                 output=detail(output,work))
        results.append(row)
        print('Passed' if ok else row['output'][-550:],flush=True)
        data=dict(compiler_pin=env['K_PIN'],rust_pin=env['EXACT3_PIN'],
                  source_sha256=hashlib.sha256((work/'canvas.lsrk').read_bytes()).hexdigest(),
                  results=results)
        Path('host.json').write_text(json.dumps(data,indent=2)+'\n')
    if not all(r['passed'] for r in results):
        raise SystemExit('Host build failures retained in host.json')


if __name__=='__main__':
    host(Path(os.environ['CARGO_TARGET_DIR'])/'canvas-work')
