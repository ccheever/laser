"""Compile the pinned path and overlay methods without a CLI driver."""
import os
from pathlib import Path
src=Path(os.environ['RUST_TREE'])/'contract/cli/src'
cx=(src/'cx.rs').read_text()
session=(src/'session.rs').read_text()
start=session.index('    pub fn set_contract_overlay(')
methods=cx[cx.index("    pub(crate) fn empty()"):cx.index('    /// Try to parse')]
set_overlay=session[start:session.index('    /// Replaces all',start)]
paths=cx[cx.index('pub(crate) fn contract_key('):]
Path('context_methods.rs').write_text('impl CompileCx {\n'+methods+set_overlay+'}\n'+paths)
