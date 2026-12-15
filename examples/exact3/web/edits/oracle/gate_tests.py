"""Exercise the exit policy even on a host where every Rust test passes."""
from copy import deepcopy
from pathlib import Path
from tempfile import TemporaryDirectory
from gate import assess, comparison


def gate_tests(work):
    clean = dict(binaries=1, passed=1, failed=0, ignored=0, targets=[], failures={}, exit=0)
    ok = {'linked-'+k:deepcopy(clean) for k in ('scoped','routes','web')}
    assert assess(ok)['rung3'] and assess(ok)['passed']
    with TemporaryDirectory(dir=work) as directory:
        pair = deepcopy(ok)
        for side in ('linked','stock'):
            path = Path(directory)/(side+'.txt')
            path.write_text('---- regression stdout ----\nassertion failed at line 3\n')
            pair[side+'-web'] = dict(clean,passed=int(side=='linked'),failed=1,
                failures={'regression':'test.rs:3:1'},targets=['--test web'],output=str(path),exit=101)
        linked,stock = pair['linked-web'],pair['stock-web']
        stock['comparison'] = comparison(linked,stock)
        assert assess(pair)['passed'] and not assess(pair)['rung3']
        cases = []
        def reject(name, runs):
            assert not assess(runs)['passed'],name
            cases.append(name)
        missing = deepcopy(pair)
        del missing['stock-web']
        reject('no stock result',missing)
        for label,change in [('changed panic',dict(failures={'regression':'test.rs:4:1'})),
                             ('new failure',dict(clean)),('crash',dict(exit=-6)),
                             ('lost target',dict(binaries=0))]:
            changed = deepcopy(pair)
            other = changed['stock-web']
            other.update(change)
            other['comparison'] = comparison(linked,other)
            reject(label,changed)
        Path(stock['output']).write_text('---- regression stdout ----\nwrong CSS at line 3\n')
        stock['comparison'] = comparison(linked,stock)
        reject('same location with different message',pair)
        scoped = deepcopy(ok)
        scoped['linked-scoped'] = linked
        reject('scoped failure',scoped)
        return dict(accepted=['clean','reproduced'], rejected=cases)
