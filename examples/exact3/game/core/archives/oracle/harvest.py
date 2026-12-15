"""Add recording calls to fixture copies. The linked oracle crate stays intact."""
import os
from pathlib import Path
src=Path(os.environ['RUST_TREE'])/'game/core/tests'
auto=(src/'autosave_019.rs').read_text()
auto=auto.replace('    assemble_autosave, components,','    components,')
auto+='\nuse crate::assemble_autosave;\n'
auto=auto.replace(".commit(", ".logged(")+"\nuse crate::Logged;\n"
Path('auto.rs').write_text(auto)
import re
frozen=(src/'frozen_snapshot_018.rs').read_text()
frozen,n=re.subn(r'(\w+)\.freeze\(\)',r'crate::capture(&\1)',frozen)
assert n==6,n
Path('frozen_cases.rs').write_text(frozen)
