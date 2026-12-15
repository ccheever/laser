"""Add recording calls to fixture copies. The linked oracle crate stays intact."""
import os
from pathlib import Path
src=Path(os.environ['RUST_TREE'])/'game/core/tests'
auto=(src/'autosave_019.rs').read_text()
auto=auto.replace('    assemble_autosave, components,','    components,')
auto+='\nuse crate::assemble_autosave;\n'
Path('auto.rs').write_text(auto)
