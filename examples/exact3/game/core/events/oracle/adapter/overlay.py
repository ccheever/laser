"""Build out of tree. Keep every test byte identical."""
import os
from pathlib import Path
import shutil
import sys

here = Path(__file__).resolve().parent
reference = Path(os.environ["RUST_TREE"])
root = Path(sys.argv[1])
shutil.copytree(reference, root, symlinks=True, ignore=shutil.ignore_patterns('.git', 'target'))
src = root / 'game/core/src'
with (src/'lib.rs').open('a') as f:
    f.write('''
#[allow(unsafe_code, unused_imports, dead_code)]
mod events {
    #[link(name="events",kind="static")]
    extern "C" {}
    include!(env!("EVENTS_ABI"));
}
''')
shutil.copyfile(here/'development.rs',src/'development.rs')
contacts = src/'input/contacts.rs'
contacts.write_text(contacts.read_text().split('#[cfg(exact_game_two_contacts)]\nimpl HeldContact')[0]
                    + (here/'contacts.rs').read_text())
for file in (root/'game').rglob('*.rs'):
    if 'tests' in file.parts or file.name.endswith('_tests.rs'):
        assert file.read_bytes() == (reference/file.relative_to(root)).read_bytes()
