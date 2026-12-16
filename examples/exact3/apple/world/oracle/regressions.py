"""Run the audit's path, declaration and failure-comparison controls."""
from pathlib import Path
import tempfile
from join import declarations
from paths import executable
from parity import comparison,repeat_match

def run_checks(work):
    body=declarations(Path('vendor/base/number.lsrk').read_text())['base_inverse']
    assert body.endswith('\n\n\treturn 0')
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        root=Path(tmp)
        target=root/'real'
        target.mkdir()
        alias=root/'alias'
        alias.symlink_to(target,target_is_directory=True)
        pattern=r'Running tests/world_host.rs \((.+)\)'
        def resolve(path):
            return executable(f'Running tests/world_host.rs ({path})',pattern,'world_host',target)
        binary=target/'world_host-test'
        binary.touch()
        assert resolve(alias/binary.name)==binary
        escape=target/'world_host-outside'
        outside=root/'world_host-outside'
        outside.touch()
        escape.symlink_to(outside)
        try: resolve(escape)
        except AssertionError: pass
        else: raise AssertionError('accepted binary outside target')
    a=dict(finished=True,tests=['a'],failed=['b'],missing={})
    assert comparison(a,a)['ok']
    assert not comparison(a,dict(a,tests=['b'],failed=['a']))['ok']
    assert not comparison(a,dict(a,finished=False))['ok']
    assert not comparison(a,dict(a,missing={'a':['aw_event']}))['ok']
    rows=[dict(pair=i,arm=arm,ok=True) for i in range(3) for arm in ('stock','integrated')]
    assert repeat_match(rows) and not repeat_match(rows[:-1])
    rows[1].update(ok=False,diagnostics=['M4: stopped'])
    assert not repeat_match(rows)
    rows[0].update(ok=False,diagnostics=['M4: stopped'])
    assert repeat_match(rows)
