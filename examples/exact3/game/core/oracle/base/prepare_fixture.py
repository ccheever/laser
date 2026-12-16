"""Use the argument record and typed transform from the Core test."""
import os
from pathlib import Path

src = (Path(os.environ['RUST_TREE'])/'game/core/tests/input_current.rs').read_text()
fields = src[src.index('#[derive('):src.index('#[derive(Clone, Default)]')]
step = src[src.index('data::migrate::<Fields, Fields>'):]
step = step[:step.index('],')]
Path('prepare_def.rs').write_text(fields + '\nfn named() -> data::Migration {\n' + step + '\n}\n')
