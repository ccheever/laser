"""Link K into a scratch tree. The original implementation and tests stay untouched."""
from pathlib import Path
import os, shutil, sys
here=Path(__file__).parent
original=Path(os.environ['RUST_TREE'])
dest=Path(sys.argv[1])/'integrated'
if not dest.exists():
    shutil.copytree(original,dest,symlinks=True,ignore=shutil.ignore_patterns('target','.git'))
src=dest/'game/core/src'
stock=original/'game/core/src'
shutil.copyfile(here/'cells.rs',src/'page_cells.rs')
shutil.copyfile(here/'loans.rs',src/'page_loans.rs')
shutil.copyfile(here/'index.rs',src/'paged_index.rs')
(src/'lib.rs').write_text((stock/'lib.rs').read_text()+'''
mod page_loans;
mod page_cells;
#[allow(unsafe_code, unused_imports, dead_code)]
mod pages_abi {
    #[link(name="pages", kind="static")]
    extern "C" {}
    include!(env!("PAGES_ABI"));
}
''')
shutil.copyfile(here/'map.rs',src/'paged.rs')
shutil.copyfile(here/'stream.rs',src/'paged/stream.rs')
shutil.copyfile(here/'blocks.rs',src/'paged/blocks.rs')
shutil.copyfile(here/'hash.rs',src/'paged/hash.rs')
import resource_slot
resource_slot.install(stock,src)
from store import install
install(original,dest)
for file in (dest/'game').rglob('*.rs'):
    if 'tests' in file.parts or file.name.endswith('_tests.rs'):
        assert file.read_bytes()==(original/file.relative_to(dest)).read_bytes()
