"""Borrow production expressions verbatim from the pinned source.

Keep the Rust selection loops intact. The compiler and filesystem in
the recorder return their arguments so the oracle can observe ordering.
"""
from pathlib import Path
import os

def block(source,head,stop):
    start=source.index(head)
    return source[start:source.index(stop,start)]

def generate(work):
    tree=Path(os.environ["RUST_TREE"])
    source=tree/'apple/tool/src/build/native_views'
    main=source.with_suffix('.rs').read_text()
    local=(source/'local.rs').read_text()
    codegen=(tree/'modules/schema/src/codegen.rs').read_text()
    body=Path("oracle/ownership.rs").read_text()
    for token,original in [
        ('SELECT_BODY',block(main,'pub(crate) fn select(', '#[cfg(test)]')),
        ('ROOT_BODY',block(main,'let mod_dir = app_dir.join', '\n')),
        ('PASCAL',block(codegen,'pub fn pascal_slug','fn snake_slug')),
        ('CLAIM',block(local,'        let stem = codegen::pascal_slug','        let schema = local::load')),
        ('PROVIDER',block(local,'struct Provider {','pub fn has_calls')),
        ('PATHS',block(local,'                    sources.extend(paths.iter()', '\n')),
        ('PUBLISH',block(local,'        result.providers.push(Provider {','\n    }')),
        ('COMPILE',block(local,'            for provider in &self.providers {\n                let name','            args.extend(libs)')),
    ]:
        assert token in body
        body=body.replace(token,original)
    fs=Path('oracle/filesystem.rs').read_text().replace('DISCOVERY_BODY',block(main,'pub fn discover_swift_sources','/// Discover and validate'))
    reuse=(source/'reuse.rs').read_text()
    rust=block(reuse,'fn cache_flags(','#[cfg(').replace('pub(in crate::build) ','')
    rust=rust.replace('    host.extend([','    note(4);\n    host.extend([')
    rust=rust.replace('    let mut it = args.iter()', '    note(7);\n    let mut it = args.iter()')
    job=Path('oracle/compiler_job.rs').read_text().replace('REUSE_IMPLEMENTATION',rust)
    body+='\nmod jobs {\n'+job+'\n}\n'
    framework=(source/'frameworks.rs').read_text()
    stage=block(framework,'    fn stage(&self','\n}\n')
    stage=stage.replace('use std::os::unix::fs::symlink;', '').replace('super::super::resident::copy_dir','copy_dir').replace('dir.is_dir()','probe_dir(&dir)').replace('copy.is_symlink() || copy.exists()', 'false')
    tasks=Path('oracle/staging.rs').read_text().replace('IMAGE_STAGE',stage)
    tasks=tasks.replace('IMAGE_ROW',block(framework,'struct Framework','fn check_tree'))
    tasks=tasks.replace('IMAGE_CHECK', block(framework,'        for framework in &dynamic','        args.extend(strings').replace('in &dynamic', 'in dynamic'))
    body+='\nmod staging {\nuse std::fs;\n'+tasks+'\n}\n'
    (work/'ownership.rs').write_text(body+'\nmod filesystem {\n'+fs+'\n}\n')
