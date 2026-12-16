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
                message+='\n'+('Lean cutpoint failures in '+', '.join(failures) if failures else output[:600])
            except ValueError:
                message+='\n'+output[:600]
        for name in ['TMPDIR','LASER']:
            message=message.replace(os.environ[name],'$'+name)
        report['failure']=message
        print(message,flush=True)
        return False
try:
    if trial(groups,log):
        for mode in ('scope','windows'):
            log[mode]=json.loads(subprocess.check_output(['node','oracle/siblings.mjs',work/'joined/webjoined.wasm',mode],cwd=dest.parent))
    else:
        if 'conflicting json.lsrk' in log['failure'] and 'records/vendor/op' in log['failure']:
            subset=[g for g in groups if g!='records']
            trial(subset,log.setdefault('subset',{'groups':subset}))
        owners=[g for g in groups if g in ('embed','sanitize','facts','bindings')]
        trial(owners,log.setdefault('lead',{'groups':owners}))
        related=[g for g in groups if g in ('embed','sanitize','facts','derives','expressions','windows','bindings','shapes')]
        trial(related,log.setdefault('with_expressions',{'groups':related}))
        scope=[g for g in related if g!='windows']
        scoped=log.setdefault('scoped',{'groups':scope})
        if trial(scope,scoped):
            scoped['replay']=json.loads(subprocess.check_output(['node','oracle/siblings.mjs',work/'joined/webjoined.wasm','scope'],cwd=dest.parent))
        focused=[g for g in related if g!='expressions']
        report=log.setdefault('dependencies',{'groups':focused})
        if trial(focused,report):
            report['replay']=json.loads(subprocess.check_output(['node','oracle/siblings.mjs',work/'joined/webjoined.wasm'],cwd=dest.parent))
        else:
            # Report the failed group intact above. Also exercise the actual
            # cold-window dependency alone, keeping its source unchanged.
            sources=join.sources
            def cold_sources(group):
                if group=='windows': return [Path('windows/cold.lsrk')]
                return sources(group)
            cold=log.setdefault('cold_only',{'groups':focused,'windows':['windows/cold.lsrk']})
            join.sources=cold_sources
            try:
                if trial(focused,cold):
                    cold['replay']=json.loads(subprocess.check_output(['node','oracle/siblings.mjs',work/'joined/webjoined.wasm'],cwd=dest.parent))
            finally:
                join.sources=sources
        sys.exit(1)
finally:
    dest.write_text(json.dumps(log,indent=2)+'\n')
