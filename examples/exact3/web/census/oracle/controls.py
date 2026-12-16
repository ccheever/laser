"""Compare failures absent or at different sites in the lead's stock report."""
from pathlib import Path
import json
import os
import re
import shlex
import subprocess
from integration import command, execute


def scrub(log, work):
    for base,name in [(str(work),'$WORK'), (os.environ['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR'),
                      (str(Path.cwd().parent),'$WEB'),(os.environ['HOME'],'$HOME')]:
        log = log.replace(base,name)
    return '\n'.join(s.rstrip() for s in log.splitlines()).strip()+'\n'


def compare(work):
    groups = {
        'exact-static-web': (['--test','authored_data','--test','caltrain-home'],[
            'drawing_regressions::a_deep_drawer_record_refuses_at_its_first_nested_field',
            'every_browser_fixture_script_parses_without_a_browser']),
        'exact-web-routes-check': ([],['declared_split::declared_split_byte_record']),
    }
    report = dict(compiler_pin=os.environ['K_PIN'],rust_pin=os.environ['EXACT3_PIN'],
                  rustc=subprocess.check_output(['rustc','--version'],text=True).strip(),
                  runs=[],differences=[])
    results = {}
    for tree in ['oracle-tree','reference']:
        for pkg,(flags,cases) in groups.items():
            name = 'control-'+tree+'-'+pkg
            cmd = command(pkg,flags+['--','--exact','--nocapture','--test-threads=1',*cases])
            log,code = execute(work,work/tree,name,cmd)
            data = scrub(log,work)
            output = Path('oracle/failures')/(name+'.txt')
            output.write_text(data)
            summary = re.findall(r'(?m)^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',log)
            counts = [sum(int(row[i]) for row in summary) for i in range(3)]
            assert sum(counts[:2])==len(cases),data[-1000:]
            sites = dict(re.findall(r"(?m)^thread '([^']+)' .*?panicked at ([^\n]+):$",log))
            errors = {key:sites[key] for key in cases if key in sites}
            assert len(errors)==counts[1],(name,errors,counts)
            if tree=='oracle-tree':
                results.update({key:errors.get(key) for key in cases})
            else:
                report['differences'].extend(key for key in cases if results[key]!=errors.get(key))
            report['runs'].append(dict(tree=tree,command=scrub(shlex.join(cmd),work).strip(),
                exit=code,summary=counts,panics=errors,output=str(output)))
            print(name,counts,errors,flush=True)
    Path('oracle/local-controls.json').write_text(json.dumps(report,indent=2)+'\n')
    if report['differences']:
        raise RuntimeError(report['differences'])


if __name__=='__main__':
    compare(Path(os.environ['TMPDIR']).resolve().parent)
