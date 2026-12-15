"""Replace the five proof helpers in the scratch CLI. Preserve callers."""
from pathlib import Path

here = Path(__file__).resolve().parent
modules = ('strings','terms','zero')
bindings = modules


def install(tree, source, digest):
    path = Path('contract/cli/src/lean.rs')
    original = (source/path).read_text()
    assert original == (tree/path).read_text()
    a = original.index('/// A Lean string literal:')
    b = original.index('fn list<T>',a)
    assert '#[test]' not in original[a:b]
    bridge = '// '+digest+'\nuse contract_types::Shapes;\n'
    bridge += 'mod proof_types;\nuse proof_types::Terms;\n'
    bridge += (here/'strings.rs').read_text() + (here/'terms.rs').read_text()
    (tree/path).write_text(original[:a]+bridge+original[b:])
    (tree/path).with_suffix('').joinpath('proof_types.rs').write_text((here/'types.rs').read_text())
