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
    code=replace(code,'verify_role_threshold_raw','    crate::xtc_signing::threshold(role,payload,signatures)')
    code=replace(code,'verify_origin_checkpoint','    crate::xtc_signing::verify(root,root_sha256,bytes)')
    path.write_text(code)
