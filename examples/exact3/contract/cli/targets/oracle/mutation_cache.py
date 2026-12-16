"""The Wasm comparison is the only stage run on a mutation."""
from hashlib import sha256
import json

import audit
import check as c


cache = c.oracle/'mutations.json'


def digest(data):
    return sha256(data).hexdigest()


def inputs(cases):
    # Every fault is compiled with the entire group and the same replay
    # source. A change to a dependency invalidates the combined sweep.
    paths = [c.here/'ORDER',c.here/'imports.lsrk',*(c.here/x for x in (c.here/'ORDER').read_text().split())]
    # The separate admission join alone imports digest.lsrk. The
    # original prefix and legacy vectors are still byte-identical.
    paths.extend(f for f in (c.here/'vendor').rglob('*.lsrk')
                 if f!=c.here/'vendor/base/digest.lsrk')
    paths.extend(c.here.parent/'shared'/f for f in ('shared.lsrk','diagnostics.lsrk'))
    paths.extend(c.oracle/f for f in ('audit.py','check.py','join.py','mutate.py','wasm.js',
                                      'replay.lsrk','calls.tsv','vectors.tsv'))
    return dict(compiler=c.pin, reference=c.evidence['exact3_pin'],
                cases=digest(cases.encode()),
                files={str(f.relative_to(c.here.parent)): digest(f.read_bytes()) for f in sorted(paths)})


def validate(items):
    samples=[x for x in items if 'mutations' in x]
    targeted=[x for x in items if 'caught_by' in x]
    assert len(samples)+len(targeted)==len(items)
    names=(c.here/'ORDER').read_text().split()
    assert sorted('audit_'+n for n in names)==sorted(x['name'] for x in samples)
    for x in samples:
        assert x['mutations']==x['refused']==len(x['sample'])==4 and not x['survivors']
        assert all(m['result']=='refused' for m in x['sample'])
    assert len(targeted)==len({x['name'] for x in targeted})==36
    for x in targeted:
        assert x['was'] in (c.here/x['file']).read_text() and x['was']!=x['became']
    assert all(x['refused'] and x['exit']!=0 and x['caught_by'].startswith('test_cli_targets_') for x in targeted)
    return dict(sampled=sum(x['mutations'] for x in samples),targeted=len(targeted),
                refused=sum(x['refused'] for x in items))


def record(cases, items):
    data=inputs(cases)
    totals=validate(items)
    cache.write_text(json.dumps(dict(inputs=data,results=items),indent=2)+'\n')
    c.evidence.update(mutation_inputs=data, mutation_totals=totals)


def check(cases):
    previous=json.loads(cache.read_text()) if cache.exists() else {}
    data=inputs(cases)
    if previous.get('inputs')==data:
        items=previous['results']
        totals=validate(items)
        c.evidence['rungs']['2'].extend(items)
        c.evidence.update(mutation_inputs=data,mutation_totals=totals)
        print('Validated recorded mutation results',totals)
    else:
        raise AssertionError('The original sweep inputs changed. Run a focused --fast sweep before reuse.')
    c.save()
