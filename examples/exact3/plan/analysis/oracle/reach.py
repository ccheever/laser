"""Measure runtime entry to every local K function, one checked probe at a time."""
from pathlib import Path
import os, re, subprocess, sys, tempfile

src = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(src))
from join import modules, join

suites = dict(modules)
suites['production'] = modules['delivery'].replace('oracle/linked','authority') + ' oracle/production_test'
suites['page'] += ' oracle/refusal'
for name in suites:
    if (src/'oracle'/('private_'+name+'.lsrk')).exists():
        suites[name] += ' oracle/private_'+name

def run(path, group, body):
    path.write_text(body)
    prod = group == 'production'
    return subprocess.run([os.environ['PA_PILOT'],path,'delivery' if prod else group],
        cwd=src, env=dict(os.environ, PA_PRODUCTION=str(int(prod))),
        stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)

def probe(body, func):
    match = re.search(r'^(?:pub )?fn '+func+r'\(.*\n(?:\t(?:facets|certify) [^\n]*\n)*',body,re.M)
    pos = match.end()
    check = '\tlet visit=pa_observe(s: b"", i: 0)\n'
    helper = '\nfn pa_observe(s: Slice[u8], i: u32) -> u8:\n\treturn s[i]\n'
    return body[:pos]+check+body[pos:]+helper

with tempfile.TemporaryDirectory() as td:
    path = Path(td)/'probe.lsrk'
    bodies = {name:join(parts) for name,parts in suites.items()}
    for name, body in bodies.items():
        baseline = run(path,name,body)
        assert not baseline.returncode, baseline.stdout
    print('file\tfunction\tsuite')
    for f in sorted(src.glob('*.lsrk')):
        for func in re.findall(r'^(?:pub )?fn (pa_\w+)\(',f.read_text(),re.M):
            for name,parts in suites.items():
                if f.stem not in parts.split():
                    continue
                proc = run(path,name,probe(bodies[name],func))
                if proc.returncode:
                    assert 'Trap' in proc.stdout, proc.stdout
                    print(f.name,func,name,sep='\t',flush=True)
                    break
            else:
                raise RuntimeError(f'{func} was never entered')
