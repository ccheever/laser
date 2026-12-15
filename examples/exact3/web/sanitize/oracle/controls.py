"""Re-run the same failures without the adapter, retaining every original verdict."""
import importlib.util
import os
from pathlib import Path
import re
import shlex
import subprocess
from capture import r, tree, w
from integration import offline, lead, session_temp

spec = importlib.util.spec_from_file_location('controls', '../oracle/controls.py')
controls = importlib.util.module_from_spec(spec)
spec.loader.exec_module(controls)


def compare_failures(stage,clean):
    prefix = 'assigned-' if stage.get('scope')=='assigned' else ''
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
    for pkg in packages:
        if pkg not in stage:
            continue
        label = prefix+pkg
        options['TMPDIR'] = str(session_temp(pkg))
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
        stage['controls'][pkg]=report
        print(report,flush=True)
