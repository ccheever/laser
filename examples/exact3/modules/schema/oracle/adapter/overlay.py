"""Overlay only replaced functions in the scratch crate. Preserve every test byte."""
from pathlib import Path
import re, shutil

def replace(text, name, code):
    m = re.search(r'(?m)^([ ]*)(?:pub )?fn '+name+r'\b', text)
    assert m, name
    end=text.index('\n'+m[1]+'}',m.end())+len(m[1])+2
    return text[:m.start()]+code+text[end:]


def install(src, orig, adapter):
    for p in orig.rglob('*.rs'):
        shutil.copyfile(p,src/p.relative_to(orig))
    (src/'k').mkdir(exist_ok=True)
    shutil.copyfile(adapter/'lib.rs',src/'k.rs')
    shutil.copyfile(adapter/'wire.rs',src/'k/wire.rs')
    lib=src/'lib.rs'
    lib.write_text(lib.read_text()+'\nmod k;\n')
    android=src/'android.rs'
    tests=android.read_text().split('#[cfg(test)]',1)[1]
    android.write_text((adapter/'android.rs').read_text()+'\n#[cfg(test)]'+tests)
    cg=src/'codegen.rs'
    cg.write_text(replace(cg.read_text(),'pascal_slug',
        'pub fn pascal_slug(s: &str) -> String { crate::k::call(crate::k::ms_pascal_slug,s.as_bytes()).unwrap() }'))
    dg=src/'digest.rs'
    body=replace(dg.read_text(),'target_impl_digest',
        'pub fn target_impl_digest(inputs: &TargetImplInputs) -> String { crate::k::call(crate::k::ms_target_impl_digest,&crate::k::wire::impl_inputs(inputs)).unwrap() }')
    body=replace(body,'sha256_hex',
        'pub fn sha256_hex(bytes: &[u8]) -> String { crate::k::call(crate::k::ms_sha256_hex,bytes).unwrap() }')
    body=replace(body,'hash_named_section','')
    body=replace(body,'hex_lower','')
    dg.write_text(body.replace('use sha2::{Digest, Sha256};',''))
