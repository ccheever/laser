"""Reproduce the shared assembly without updating the lead's outputs."""
import csv,json,os,subprocess,sys
from pathlib import Path
dest=Path('combined.json').resolve()
os.chdir('..')
sys.path.insert(0,'oracle')
import join
groups=[row['group'] for row in csv.DictReader(open('GROUPS.tsv'),delimiter='\t') if Path(row['group']).is_dir()]
log={'groups':groups,'compiler_pin':os.environ['K_PIN']}
work=Path(os.environ['TMPDIR'])

def trial(group_names,report):
    try:
        join.build(group_names,work,report)
        return True
    except (ValueError,subprocess.CalledProcessError,AssertionError) as error:
        message=str(error) or repr(error)
        if isinstance(error,subprocess.CalledProcessError) and error.stderr:
            message+='\n'+error.stderr[:1200]
        if isinstance(error,subprocess.CalledProcessError) and error.stdout:
            output=error.stdout
            if isinstance(output,bytes): output=output.decode(errors='replace')
            try:
                obj=json.loads(output)
                failures=sorted({r['fn'] for r in obj.get('diagnostics',[]) if r.get('reason_code')=='LEAN_CUTPOINT_FAIL'})
                errors=[row.get('message','') for row in obj.get('diagnostics',[]) if row.get('message')]
                message+='\n'+('Lean cutpoint failures in '+', '.join(failures) if failures else ('\n'.join(errors[:10]) or output[:600]))
            except ValueError:
                message+='\n'+output[:600]
        for name in ['TMPDIR','LASER']:
            message=message.replace(os.environ[name],'$'+name)
        report['failure']=message
        print(message,flush=True)
        return False
def consumers(report):
    wasm=work/'joined/webjoined.wasm'
    for mode in ('scope','windows'):
        report[mode]=json.loads(subprocess.check_output(['node','oracle/siblings.mjs',wasm,mode],cwd=dest.parent))
    report['bindings_calls']=int(subprocess.check_output(['node','oracle/wasm.mjs',wasm],cwd=dest.parent))

try:
    if trial(groups,log):
        consumers(log)
    else:
        # Keep every dependency of the active walk and the expression,
        # shape, derive and window probes, including the implicit callers.
        closure=set('embed sanitize facts derives expressions windows bindings shapes active lower edits events hooks controls'.split())
        related=[g for g in groups if g in closure]
        report=log.setdefault('dependencies',{'groups':related})
        if trial(related,report):
            consumers(report)
        sys.exit(1)
finally:
    dest.write_text(json.dumps(log,indent=2)+'\n')
