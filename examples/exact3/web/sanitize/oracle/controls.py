"""Re-run the same failures without the adapter, retaining every original verdict."""
import importlib.util
import os
from pathlib import Path
import re
import shlex
import subprocess
from capture import r, tree, w
from integration import offline, lead

spec = importlib.util.spec_from_file_location('controls', '../oracle/controls.py')
controls = importlib.util.module_from_spec(spec)
spec.loader.exec_module(controls)


def retry_short(stage, prefix, clean):
    """Repeat an entire linked session suite if IPC allocation hit the path limit."""
    retries = []
    for pkg in ['exact-session-verify','exact-session-web']:
        if pkg not in stage:
            continue
        prior = (w/(prefix+pkg+'.log')).read_text()
        if 'path must be shorter than SUN_LEN' not in prior:
            continue
        # The parent is the shortest scratch directory provided by the caller.
        if str(w/'exact-sock-') not in prior:
            continue
        label = prefix+'short-'+pkg
        trace = w/(label+'.calls')
        trace.write_text('')
        options = dict(os.environ,SANITIZE_DIR=str(w), SANITIZE_CONSTANTS=str(w/'constants.rs'),
                       SANITIZE_TRACE=str(trace),CARGO_NET_OFFLINE='true',CARGO_PROFILE_TEST_DEBUG='0',
                       RUST_TEST_THREADS='1',TMPDIR=str(w.parent),
                       NODE_OPTIONS='--require="'+str(Path('../oracle/tempdir.cjs').resolve())+'"')
        cmd = offline()+['cargo','test','--offline','--locked','--no-fail-fast','--manifest-path',
                         str(tree/'Cargo.toml'),'-p',pkg]
        stage['commands'].append(clean('TMPDIR='+str(w.parent)+' SANITIZE_TRACE='+str(trace)+' '+shlex.join(cmd)))
        print('Repeating with shorter temporary paths',pkg,flush=True)
        log = w/(label+'.log')
        with log.open('w') as stream:
            p = subprocess.run(cmd,env=options,stdout=stream,stderr=subprocess.STDOUT)
        output = log.read_text()
        with trace.open() as stream:
            result = dict(lead.totals(output),exit=p.returncode,calls=sum(1 for _ in stream))
        if p.returncode:
            result['failure_output'] = lead.diagnostics(label,output,clean)
        stage.setdefault('short_path_retry',{})[pkg] = result
        print(result,flush=True)
        retries.append((pkg,label,w.parent))
    return retries


def compare_failures(stage,clean):
    prefix = 'assigned-' if stage.get('scope')=='assigned' else ''
    retries = retry_short(stage,prefix,clean)
    # Restore a pristine tree with the same paths. Refresh both modified
    # files so Cargo also notices the rollback to older timestamps.
    from capture import copy
    copy()
    for name in ['web/build.rs','web/src/sanitize.rs']:
        (tree/name).touch()
        assert (tree/name).read_bytes()==(r/name).read_bytes()
    options = dict(os.environ,CARGO_NET_OFFLINE='true',CARGO_PROFILE_TEST_DEBUG='0',
                   RUST_TEST_THREADS='1',TMPDIR=str(w),
                   NODE_OPTIONS='--require="'+str(Path('../oracle/tempdir.cjs').resolve())+'"')
    stage['controls'] = {}
    packages = ['exact-static-web','exact-session-web','exact-session-verify']
    original = [(p,prefix+p,w.parent if p=='exact-session-web' else w) for p in packages if p in stage]
    for pkg,label,tmp in original+retries:
        options['TMPDIR'] = str(tmp)
        prior = (w/(label+'.log')).read_text()
        failed = controls.errors(prior)
        if not failed:
            continue
        targets = sorted(set(re.findall(r'-p '+pkg+r' (--lib|--test [\w-]+)`', prior)))
        assert targets
        cmd = offline()+['cargo','test','--offline','--locked','--no-fail-fast','--manifest-path',
                         str(tree/'Cargo.toml'),'-p',pkg,*[a for t in targets for a in t.split()],
                         '--','--exact',*sorted(failed)]
        stage['commands'].append(clean('TMPDIR='+options['TMPDIR']+' '+shlex.join(cmd)))
        print('Running stock controls',pkg,flush=True)
        log = w/('control-'+label+'.log')
        with log.open('w') as stream:
            result = subprocess.run(cmd,env=options,stdout=stream,stderr=subprocess.STDOUT)
        output = log.read_text()
        stock = controls.errors(output)
        report = dict(lead.totals(output),exit=result.returncode,only_linked=sorted(failed-stock),
                      only_stock=sorted(stock-failed),location_differences=controls.location_differences(prior,output))
        if result.returncode:
            report['failure_output']=lead.diagnostics('stock-'+label,output,clean)
        stage['controls'][label[len(prefix):]]=report
        print(report,flush=True)
