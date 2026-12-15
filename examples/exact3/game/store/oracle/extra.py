"""Execute the same group scenarios against stock Rust and the runtime adapter."""
import json
import os
from pathlib import Path


def modules(work):
    original = (Path(os.environ['LANE_ROOT'])/'rust/game/store/tests/tools.rs').read_text()
    tool = work/'store-tools.rs'
    tool.write_text(original[original.index('use exact_game_data'):original.index('/// The source line')])
    os.environ['STORE_TOOLS'] = str(tool)
    tests = Path(os.environ['LANE_ROOT'])/'rust/game/store/tests'
    for name in ('poison', 'lifecycle', 'fallback_contract'):
        text = (tests/(name+'.rs')).read_text()
        path = work/(name+'.rs')
        path.write_text(text[text.index('use exact_game_'):])
        os.environ['STORE_'+name.upper()] = str(path)
    parts = []
    calls = []
    for path in sorted(Path('.').glob('*/oracle/observe.rs')):
        name = path.parts[0]
        parts.append(f'#[path={json.dumps(str(path.resolve()))}] mod observe_{name};')
        calls.append(f'    observe_{name}::observe();')
    source = work/'groups.rs'
    source.write_text('\n'.join(parts + ['fn observe_groups() {', *calls, '}'])+'\n')
    os.environ['STORE_GROUPS'] = str(source)


def vectors(work, run, cargo):
    modules(work)
    output = run('cargo', 'run', *cargo, '--quiet', '--bin', 'store-groups')
    expected = ''.join(p.read_text() for p in sorted(Path('.').glob('*/oracle/vectors.csv')))
    (work/'extra.csv').write_text(output)
    assert output == expected, 'Group vectors differ from the original Rust execution'
    return output
