"""Join a copy of the core and project the functions reached by one oracle suite."""
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

root=Path(__file__).resolve().parents[1]
def manifest(base, path):
    return [base / p for p in (base/path).read_text().splitlines() if p and not p.startswith('#')]

def library():
    files=manifest(root.parent,'base/join')
    files += [root/'vendor/game/data'/(f+'.lsrk') for f in ('reader','codec','shape')]
    files += manifest(root,'join') + [root/'commands.lsrk']
    return ''.join(f.read_text() for f in files)

def project(src, pattern):
    declarations={}
    for m in re.finditer(r'^(?:pub )?(?:fn|const|record|sum) (\w+).*\n(?:\t.*\n)*',src,re.M):
        name=m[1]
        assert name not in declarations,name
        declarations[name]=m[0]
    wanted={name for name in declarations if re.match('test_gc_events_('+pattern+')',name)}
    assert wanted,pattern
    queue=list(wanted)
    while queue:
        for ref in re.findall(r'\b\w+\b',declarations[queue.pop()]):
            if ref in declarations and ref not in wanted:
                wanted.add(ref)
                queue.append(ref)
    return ''.join(body for name,body in declarations.items() if name in wanted)

suites = {
    'wire': 'wire_|kind|bad_|slot|anchor|stale',
    'contacts': 'contact_|slot|anchor|trim|rows_|save_corpus_limits|save2$|admit18$',
    'state': 'state_|admit|pending_|queue_|validate',
    'development': 'topics|cap|dev',
    'commands': 'cap|dev',
    'store': 'store_|stale|kind',
    'admit': 'admit|retry',
    'pending': 'pending_|save|validate',
    'snapshot': 'snapshot_|digest',
    'queue': 'queue_|insert|limit',
    'player': 'player_|press',
    'loans': 'loan_|kind',
    'projections': 'projection_|kind',
}


def probe(group):
    files = ['replay','vectors','private','pending_cases','admissions','corpus','admit_corpus','pending_corpus','snapshot_corpus']
    inputs = [root/'oracle'/(f+'.lsrk') for f in files]
    inputs += sorted((root/'oracle').glob('*_limits.lsrk'))
    src = library()+''.join(p.read_text() for p in inputs)
    program = project(src, suites[group])
    tests = re.findall(r'^pub fn (test_\w+)\(', program, re.M)
    assert tests, group
    program += 'pub fn gc_events_probe() -> u32:\n'
    for i, test in enumerate(tests):
        program += f'\tif not {test}(): return {i+1}\n'
    return program+'\treturn 0\n'


if __name__=='__main__':
    with tempfile.TemporaryDirectory() as work:
        path=Path(work)/'probe.lsrk'
        path.write_text(probe(sys.argv[1]))
        result=subprocess.run([os.environ['LASER'],'run',str(path),'--entry','gc_events_probe'],
                              cwd=work,stdout=subprocess.PIPE,text=True)
        if result.returncode or result.stdout.strip() != '0':
            print(result.stdout)
            sys.exit(1)
