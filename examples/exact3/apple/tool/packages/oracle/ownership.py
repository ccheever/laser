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
    check=block(local,'        for view in plan.views.iter().filter(|v| plan.str(v.package) == id)', '        super::calls::adapter(')
    tag=block((tree/'modules/schema/src/local.rs').read_text(),'pub fn view_tag(', 'pub fn slug(')
    requested=Path('oracle/requested.rs').read_text().replace('VIEW_TAG',tag).replace('CHECK_VIEWS',check)
    body+='\nmod requested {\n'+requested+'\n}\n'
    package=Path("oracle/package_job.rs").read_text()
    for key,first,last in [
        ('PLAN_BODY','pub fn has_calls(','pub fn macos('),
        ('ACCESS_BODY','        result.purposes.extend(', '        let grants = access'),
        ('RETAIN_BODY','    result\n        .routes','    result.receipt = '),
        ('APPLICATION_FLAGS','        let app_flags = if separate','        if self.providers.is_empty()')]:
        package=package.replace(key,block(local,first,last))
    body+='\nmod package_job {\n'+package+'\n}\n'
    fs=Path('oracle/filesystem.rs').read_text().replace('DISCOVERY_BODY',block(main,'pub fn discover_swift_sources','/// Discover and validate'))
    reuse=(source/'reuse.rs').read_text()
    rust=block(reuse,'fn cache_flags(','#[cfg(').replace('pub(in crate::build) ','')
    rust=rust.replace('    host.extend([','    note(4);\n    host.extend([')
    rust=rust.replace('    let mut it = args.iter()', '    note(7);\n    let mut it = args.iter()')
    job=Path('oracle/compiler_job.rs').read_text().replace('REUSE_IMPLEMENTATION',rust)
    body+='\nmod jobs {\n'+job+'\n}\n'
    sdk=(source/'sdk.rs').read_text()
    sdk_test=Path('oracle/sdk_jobs.rs').read_text()
    lock=block(sdk,'        if lock.is_symlink()', '        let mut args = strings')
    import re
    lock=re.sub('return Err.*;', 'return 1;',lock)
    lock=re.sub('fs::copy.*;', 'return 2;',lock)
    lock=re.sub('fs::remove_file.*;', 'return 3;',lock)
    for key,value in [
        ('SDK_UNIQUE',block(sdk,'fn unique(', 'impl Graph')),
        ('SDK_ARGS',block(sdk,'        let mut args = strings(', '        run("xcrun"')),
        ('SDK_SHOW',block(sdk,'args.push("--show-bin-path"', '\n')),
        ('SDK_DEST',block(sdk,'let target = bundle.join', '\n')),
        ('SDK_ARCHIVE',block(sdk,'let archive = bin.join', '\n')),
        ('SDK_SEARCH',block(sdk,'let mut search = vec![', '        Ok(search)').replace('bin.join("Modules").is_dir()', 'mode==3')),
        ('SDK_LOCK',lock),
    ]:
        assert key in sdk_test
        sdk_test=sdk_test.replace(key,value)
    body+='\nmod sdk_jobs {\n'+sdk_test+'\n}\n'
    framework=(source/'frameworks.rs').read_text()
    stage=block(framework,'    fn stage(&self','\n}\n')
    stage=stage.replace('use std::os::unix::fs::symlink;', '').replace('super::super::resident::copy_dir','copy_dir').replace('dir.is_dir()','probe_dir(&dir)').replace('copy.is_symlink() || copy.exists()', 'false')
    tasks=Path('oracle/staging.rs').read_text().replace('IMAGE_STAGE',stage)
    tasks=tasks.replace('IMAGE_ROW',block(framework,'struct Framework','fn check_tree'))
    tasks=tasks.replace('IMAGE_CHECK', block(framework,'        for framework in &dynamic','        args.extend(strings').replace('in &dynamic', 'in dynamic'))
    body+='\nmod staging {\nuse std::fs;\n'+tasks+'\n}\n'
    (work/'ownership.rs').write_text(body+'\nmod filesystem {\n'+fs+'\n}\n')
