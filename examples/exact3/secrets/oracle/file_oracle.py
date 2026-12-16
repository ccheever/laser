"""Run the upstream Unix file store under its own cfg(test) configuration."""
from pathlib import Path
import shutil


def generate(rust,work,run):
    tree=work/'file-reference'
    tree.mkdir(exist_ok=True)
    for path in rust.iterdir():
        if path.name in ('secrets','target','.git'):
            continue
        link=tree/path.name
        if not link.is_symlink():
            link.symlink_to(path)
    shutil.copytree(rust/'secrets',tree/'secrets',dirs_exist_ok=True)
    # Match upstream's file tests. The private constructor is available
    # to descendants of file on all Unix test builds, including Apple.
    source=tree/'secrets/src/file.rs'
    main=Path('oracle/main.rs').read_text()
    formatter=main[main.index('fn bytes('):main.index('fn names(')]
    module=Path('oracle/files.rs').read_text()
    extra='''
#[cfg(all(test,unix))]
mod oracle_vectors {
    use crate::{CredentialLease, LeasedBackend};
    use std::fmt::Write as _;
''' + formatter + module + '''
    #[test]
    fn emit_files() {
        println!("BEGIN_FILE_VECTORS");
        emit();
        println!("END_FILE_VECTORS");
    }
}
'''
    original=(rust/'secrets/src/file.rs').read_bytes()
    source.write_bytes(original+extra.encode())
    output=run('cargo','test','--offline','--locked','-p','exact-secrets','--features','desktop',
               '--lib','--','--exact','file::oracle_vectors::emit_files','--nocapture',
               '--test-threads=1',cwd=tree)
    assert output.count('BEGIN_FILE_VECTORS\n')==output.count('END_FILE_VECTORS\n')==1
    assert 'test result: ok. 1 passed' in output
    return output.split('BEGIN_FILE_VECTORS\n')[1].split('END_FILE_VECTORS\n')[0]
