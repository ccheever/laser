"""Compile the original fixture implementations in a private oracle module."""
from pathlib import Path
import os

core = Path(os.environ['RUST_TREE'])/'game/core'


def section(file, first, after):
    text = (core/file).read_text()
    assert text.count(first) == 1, first
    begin = text.index(first)
    return text[begin:text.index(after, begin)]


machine = 'src/tests/present_machine.rs'
prepare = 'src/tests/present_prepare.rs'
poison = 'tests/poison.rs'
Path('fixture.rs').write_text(''.join([
    section(machine, 'struct Compared(', '#[derive'),
    section(machine, '#[derive(Debug, Default)]\nstruct CleanupTrace', 'mod allocating'),
    section(prepare, "struct Brittle;", "components!"),
    section(prepare, '#[derive(Default)]\nstruct Control', 'impl exact_game_store::Component for Fragile'),
    'thread_local! {\n', section(poison, 'static PANIC_ON_COMPARE:', '\n'), '\n}\n',
    section(poison, 'pub struct Touchy(', '    components!'),
]))
