"""Faults in the production permutation, callback and refusal paths."""
from pathlib import Path
import os
import subprocess

edits = {
    'capacity': ('n>positions.len/2', 'n>=positions.len/2'),
    'short': ('n>positions.len/2: return 4294967295', 'n>positions.len/2: return 0'),
    'shift': ('shift>=32', 'shift>32'),
    'positions': ('positions[i]=i', 'positions[i]=0'),
    'fault': ('if not permute:', 'if permute:'),
    'odd_tail': ('if middle>n: middle=n', 'if middle>n: return 4294967295'),
    'right_tail': ('if stop>n: stop=n', 'if stop>n: return 4294967295'),
    'flip': ('src=dst', 'src=0'),
    'width': ('width=width*2', 'width=width*3'),
    'reverse': ('shift:, a:, b:)!=2', 'shift:, a:, b:)==2'),
    'key': ('seed:, shift:, a:, b:', 'seed: 0, shift:, a:, b:'),
    'salt': ('gs_query_mix(seed+%1)', 'gs_query_mix(seed+%2)'),
    'row': ('salt^as_u64(~a)', 'salt^as_u64(a)'),
    'page': ('salt^as_u64(a>>shift)', 'salt^as_u64(a)'),
    'sum': ('sum=sum*%31+%step', 'sum=sum*%30+%step'),
    'reset': ('if not carried: sum=before', 'if carried: sum=before'),
    'write': ('counts[at]=sum', 'counts[at]=before'),
    'difference': ('found=tick+1', 'found=tick'),
}
text = Path('small.lsrk').read_text()
for name, (old, new) in edits.items():
    assert text.count(old) == 1, (name, old)
    f = Path(f'edit_{name}.lsrk')
    f.write_text(text.replace(old, new))
    p = subprocess.run([os.environ['LASER'], 'test', str(f), '--target=native64'],
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    f.with_suffix('.log').write_text(p.stdout)
    if p.returncode == 0 or 'FAIL test_gc_' not in p.stdout:
        raise SystemExit(f'Surviving or invalid edit {name}\n{p.stdout[:450]}')
    f.unlink()
    print('rejected', name, flush=True)
