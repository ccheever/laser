"""Install only on a disposable copy made by the CLI group's stock driver."""
from pathlib import Path
import shutil

work = Path.cwd()
tree = work/'tree'
assert (tree/'.cli-scratch-copy').is_file()
src = tree/'contract/cli/src'
here = Path(__file__).resolve().parent
modules = ['options', 'verify']


def replace(file, first, after, code):
    path = src/file
    text = path.read_text()
    left = text.index(first)
    right = text.index(after,left)
    path.write_text(text[:left]+code+'\n'+text[right:])


replace('build.rs','fn options(', 'fn parent(', (here/'options.rs').read_text())
with (src/'main.rs').open('a') as main:
    for mod in modules:
        shutil.copy(work/f'abi/{mod}.rs',src/f'k_{mod}.rs')
        main.write(f'\nmod k_{mod};\n#[link(name="{mod}", kind="static")]\nunsafe extern "C" {{}}\n')
replace('verify.rs','pub fn run(', '#[cfg(test)]', (here/'verify.rs').read_text())
