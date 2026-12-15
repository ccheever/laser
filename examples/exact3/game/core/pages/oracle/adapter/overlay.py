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
shutil.copyfile(here/'index.rs',src/'paged_index.rs')
(src/'lib.rs').write_text((stock/'lib.rs').read_text()+'''
#[allow(unsafe_code, unused_imports, dead_code)]
mod pages_abi {
    #[link(name="pages", kind="static")]
    extern "C" {}
    include!(env!("PAGES_ABI"));
}
''')
s=(stock/'paged.rs').read_text().replace('*slot','slot')
begin=s.index('    for (i, (id, ..))')
end=s.index('    Ok(())',begin)
s=s[:begin]+'''    let declared: Vec<_> = registration.paged.iter().map(|r| r.0).collect();
    let listed: Vec<_> = registration.lists.iter().flat_map(|l| l.resources).map(|r| r.id).collect();
    let index=crate::pages_abi::gc_registration_paged(&listed, &registration.content, &declared).unwrap();
    if index as usize != declared.len() {
        return Err(crate::SimError::Shape { what: "paged resource declaration invalid; register its list and declare it paged once, without content" });
    }
'''+s[end:]
(src/'paged.rs').write_text(s)
(src/'paged/stream.rs').write_text((stock/'paged/stream.rs').read_text().replace('|(k, &slot)|','|(k, slot)|'))
for file in (dest/'game').rglob('*.rs'):
    if 'tests' in file.parts or file.name.endswith('_tests.rs'):
        assert file.read_bytes()==(original/file.relative_to(dest)).read_bytes()
