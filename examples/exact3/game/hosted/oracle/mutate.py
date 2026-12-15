"""Repeat the same survey on a fresh copy for every candidate."""
import csv
import os
import subprocess
from pathlib import Path


def survey(work):
    def read(path):
        with path.open() as source:
            return list(csv.DictReader(source, delimiter='\t'))

    def key(row):
        return tuple(row[k] for k in ('file', 'line', 'was', 'became'))

    allowed = {key(r): r['reason'] for r in read(Path('mutation-survivors.tsv'))}
    results = {}
    unexpected = []
    child = dict(os.environ, HW_SOURCE=str(Path.cwd()))
    for src in sorted(Path('.').glob('*.lsrk')):
        out = work / (src.stem + '.tsv')
        args = ['kmutate', src.name, '--root', '.', '--run', './oracle/fault.sh ' + src.name,
                '--max', '40', '--jobs', '2', '--seed', '731', '--timeout', '60', '--out', str(out)]
        if out.exists():
            out.unlink()
        result = subprocess.run(args, env=child, text=True, stdout=subprocess.PIPE,
                                stderr=subprocess.STDOUT)
        print(result.stdout, flush=True)
        (work / (src.stem + '.mutations')).write_text(result.stdout)
        if not out.exists():
            raise RuntimeError(args)
        rows = read(out)
        assert len(rows) == int(args[args.index('--max')+1]) and '0 timed out' in result.stdout, result.stdout
        refused = sum(r['result'] == 'refused' for r in rows)
        equivalent = []
        for row in rows:
            if row['result'] == 'refused':
                continue
            if row['result'] == 'SURVIVED' and key(row) in allowed:
                equivalent.append(allowed[key(row)])
            else:
                unexpected.append(row)
        results[src.name] = dict(command=' '.join(args[:-1] + ['$WORK/' + out.name]),
                                 seeded=len(rows), refused=refused, equivalent=equivalent)
    if unexpected:
        raise RuntimeError(unexpected)
    return results


# Fixed additional faults in decisions the randomized comparison survey can miss.
# These count only if the suite actually runs and at least one test rejects them.
def targeted(work):
    import re
    from fast import select, suite
    tests = suite()
    results = {}
    seeds = [
        ('load:M02', 'w[HW_HAPTICS]=0', 'w[HW_HAPTICS]=w[HW_HAPTICS]'),
        ('quote_len:M10', 'if c<32: n+=6', 'if c<31: n+=6'),
        ('less', 'order<0 or', 'order<=0 or'),
        ('lookup', 'if lo>=hi: break', 'if lo>hi: break'),
        ('object', 'n>=HW_LIMIT: return HW_BAD', 'n>HW_LIMIT: return HW_BAD'),
        ('plain', 'if n>=dst.len: return HW_BAD', 'if n>dst.len: return HW_BAD'),
        ('declare', 'if cost<as_u64(HW_LIMIT):', 'if true:'),
        ('poll:withdraw', 'if prior!=0:', 'if true:'),
        ('change', 'if event==0: return 0', 'if false: return 0'),
        ('poll:retry', 'let retry=state[0]<old', 'let retry=state[0]<=old'),
        ('snapshot:empty-key', 'if length<0: return false', 'if length<=0: return false'),
        ('snapshot:opening', 'if at==src.len or src[at]!=123:', 'if false:'),
        ('poll:M12', 'if n!=prior or not gh_eq(a: a.take(n), b: b.take(prior)):', 'if n!=prior:'),
        ('unhex', 'if text[j]==43: return 2', 'if false: return 2'),
        ('timing', 'log[0]>=HW_MAX_TIMING_SAMPLES', 'log[0]>HW_MAX_TIMING_SAMPLES'),
        ('names', 'dst[n-1]!=v', 'dst[n-1]==v'),
        ('observe', 'named[at]<tick:', 'named[at]<=tick:'),
        ('observe:termination', 'if size<=1: break', 'if size<1: break'),
        ('tape', 'if ok: return 4', 'if ok: return 8'),
        ('report', 'saved[0]=0', 'saved[0]=1'),
        ('write', 'pos: 17, n: 8', 'pos: 18, n: 8'),
        ('capture', 'if done<6:', 'if done<5:'),
        ('load', 'if step==3: return 10', 'if step==3: return 4'),
        ('pressure', 'ceiling: 120', 'ceiling: 119'),
        ('push', 'n>=GH_MAX_PENDING_HAPTICS', 'n+1>=GH_MAX_PENDING_HAPTICS'),
        ('custom', 'length>65536:', 'length>=65536:'),
        ('reply', 'if skipped: w[HW_SKIPPED]=1', 'if skipped: w[HW_SKIPPED]=0'),
        ('reply:telemetry', 'if skipped: w[HW_SKIPPED]=1', 'if true: w[HW_SKIPPED]=1'),
        ('state', 'effects=effects|4', 'effects=effects|8'),
        ('bind', 'if not bundle: return 13', 'if not bundle: return 12'),
        ('view', 'if same: return 3', 'if same: return 2'),
        ('admit', 'length>65536-used', 'length>=65536-used'),
        ('tick', 'w[HW_HAS_LAST]=1', 'w[HW_HAS_LAST]=0'),
        ('draw', 'if not picture: return 5', 'if not picture: return 7'),
        ('schedule', 'w[HW_WAIT]>period', 'w[HW_WAIT]>=period'),
        ('formed', 'if not named: return false', 'if not named: return true'),
        ('poll', 'if next<65536:', 'if next<=65536:'),
        ('publish', 'if state[1]==HW_MAX: return 2', 'if state[1]==HW_MAX: return 0'),
        ('compact', 'rows[i]=n', 'rows[i]=0'),
        ('snapshot', 'if src.len>HW_LIMIT or not gh_utf8(src):', 'if src.len>HW_LIMIT:'),
    ]
    for name, old, new in seeds:
        function = 'hw_' + name.split(':')[0]
        case = name.split(':')[-1]
        code = select(tests, {function})
        start = code.index('fn ' + function + '(')
        end = code.find('\n\n', start)
        assert old in code[start:end], (name, old)
        mutant = code[:start] + code[start:].replace(old, new, 1)
        with __import__('tempfile').TemporaryDirectory(dir=work) as d:
            path = Path(d)/'focused.lsrk'
            path.write_text(mutant)
            result = subprocess.run(['./oracle/fault.sh', '--file', str(path)],
                                    text=True, capture_output=True, timeout=60)
        log = result.stdout + result.stderr
        (work/(case+'.fault')).write_text(log)
        refused = re.findall(r'FAIL (test_hw_\w+)', log)
        if not result.returncode or '3-arm' not in log or not refused:
            raise RuntimeError((name, old, log[-500:]))
        print(function, 'refused by', refused[0], flush=True)
        results[function if case == name else case] = [old, new, refused[0]]
    return results
