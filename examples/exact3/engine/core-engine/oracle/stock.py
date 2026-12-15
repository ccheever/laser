"""Keep pinned rustc inputs separate from disposable group overlays."""


def artifacts(c):
    # Cargo drops its lock before rustc opens the rlibs. A later group
    # build in the same target directory can replace a dependency under
    # an unchanged file name. Only the pinned command uses this directory.
    command = ['cargo', 'test', '--offline', '--locked', '-p', 'exact-core-engine',
               '--lib', '--no-run', '--message-format=json', '--target-dir',
               c.target / 'core-engine' / 'stock']
    text = c.run(*command, cwd=c.rust)
    (c.scratch / 'libraries.jsonl').write_text(text)
    return text


description = ('cargo test --offline --locked -p exact-core-engine --lib --no-run '
               '--message-format=json --target-dir $CARGO_TARGET_DIR/core-engine/stock')
