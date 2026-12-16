"""Lend fixture scopes to the exact LookRows, lend, bytes and lookup bodies."""
from pathlib import Path
import os

core = Path(os.environ['RUST_TREE'])/'game/core'
rows = (core/'src/look_rows.rs').read_text()
look = (core/'src/look_read.rs').read_text()
style = (core/'tests/look_rows.rs').read_text()
Path('held_rows.rs').write_text(rows[rows.index('#[derive(Clone, Default)]'):rows.index('pub struct LookPart')].rsplit('\n}', 1)[0] + '\n}\n')
Path('held_read.rs').write_text(look[look.index('#[derive(Clone, Copy)]'):look.index('/// Checks the listing')] +
    look[look.index('pub(crate) fn bytes('):look.index('fn read<T:')])
Path('held_style.rs').write_text(style[style.index('#[derive(Clone, Copy, Data)]'):style.index('#[derive(Clone, Copy, Data)]\nstruct Body')] +
    style[style.index('const KEYS:'):style.index('struct Picture;')])
