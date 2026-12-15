"""Separate live stock equivalence from the clean integration requirement."""
import re
from join import root


def diagnostics(run):
    if not run['failed']:
        return {}
    text = (root/run['output']).read_text()
    # Rust emits its hint once per process, whichever test prints first.
    text = re.sub(r'(?m)^note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace$', '', text)
    text = re.sub(r'/web-edits/(?:linked|stock)/', '/web-edits/tree/', text)
    text = re.sub(r'/web-edits/\.tmp[A-Za-z0-9]{6}/', '/web-edits/temp/', text)
    blocks = re.findall(r'^---- (\S+) stdout ----\n(.*?)(?=^---- \S+ stdout ----|\Z)',text,re.S|re.M)
    out = {k:v.strip() for k,v in blocks}
    if len(blocks)!=run['failed'] or set(out)!=set(run['failures']):
        raise RuntimeError('incomplete failure output in '+run['output'])
    return out


def comparison(linked, stock):
    a, b = linked['failures'], stock['failures']
    x, y = diagnostics(linked), diagnostics(stock)
    return dict(only_linked=sorted(a.keys()-b.keys()), only_stock=sorted(b.keys()-a.keys()),
                different_locations=sorted(k for k in a.keys() & b.keys() if not a[k] or a[k]!=b[k]),
                different_messages=sorted(k for k in x.keys() & y.keys() if x[k]!=y[k]))


def assess(runs):
    errors = []
    matched = {}
    for key, r in runs.items():
        # A crash, failed build or missing test binary is never a test result.
        if not r['binaries'] or not (r['passed']+r['failed']) or r['exit']!=(101 if r['failed'] else 0):
            errors.append(key+' incomplete or abnormal exit')
        if r['failed']!=len(r['failures']) or (r['failed'] and not r['targets']):
            errors.append(key+' unaccounted failure')
    if runs['linked-scoped']['exit']:
        errors.append('scoped library tests failed')
    for kind in ('routes','web'):
        current = runs['linked-'+kind]
        if not current['failed']:
            continue
        stock = runs.get('stock-'+kind)
        if not stock:
            errors.append(kind+' missing live control')
            continue
        diff = stock['comparison']
        if any(diff.values()) or current['targets']!=stock['targets']:
            errors.append(kind+' differs from stock')
            continue
        if kind=='routes':
            if any(stock[k]!=current[k] for k in ('binaries','passed','ignored')):
                errors.append('routes suite totals differ')
                continue
        elif stock['passed'] or stock['ignored'] or stock['binaries']!=len(current['targets']):
            errors.append('exact web controls did not reproduce every failure')
            continue
        matched[kind] = current['failed']
    return dict(passed=not errors, errors=errors, reproduced_failures=matched,
                rung3=not errors and not matched)
