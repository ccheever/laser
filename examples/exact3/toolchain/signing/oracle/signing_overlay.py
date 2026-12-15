"""Connect the checkpoint codec to the original Unix publishing workspace."""
from pathlib import Path
import shutil

def install_signing(base,replace):
    src=base/'src'
    shutil.copyfile(Path(__file__).with_name('driver.rs'),src/'xtc_signing.rs')
    with (src/'lib.rs').open('a') as stream:
        stream.write('\n#[cfg(unix)]\nmod xtc_signing;\n')
    path=src/'trust_publish.rs'
    code=replace(path.read_text(),'format_checkpoint_payload','    crate::xtc_signing::format(header,cp)')
    code=replace(code,'parse_checkpoint_with_header','    crate::xtc_signing::parse(bytes,expected_header)')
    path.write_text(code)
