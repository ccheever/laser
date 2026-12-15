"""Install in a scratch source copy, preserving every suite and fixture."""
from pathlib import Path
import os,shutil
src=Path(os.environ['RUST_TREE'])/'contract/syntax/src'
dest=Path('work/contract/syntax/src')
shutil.copytree(src,dest,dirs_exist_ok=True)
here=Path(__file__).parent
for name in 'anatomy color_profile decorations keyframes theme states parts'.split():
    (dest/'parser'/f'{name}.rs').write_text('')
v=dest/'parser/view.rs'
s=v.read_text()
v.write_text(s[:s.index('    #[inline(never)]')]+s[s.index('    pub(super) fn view_block'):])
shutil.copy(here/'bridge.rs',dest/'parser/bridge.rs')
with (dest/'parser.rs').open('a') as f:f.write('\nmod bridge;\n')
