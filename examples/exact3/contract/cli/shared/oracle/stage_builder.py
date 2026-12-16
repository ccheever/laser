"""Private analysis word writer and the bake group's unchanged tree builder."""


def stage_builder(cli, work):
    bake = cli / 'bake'
    source = (bake / 'vendor/analysis/common.lsrk').read_text()
    prefix = next(line for line in source.splitlines() if line.startswith('const PA_FULL:')) + '\n'
    start = source.index('fn pa_word(')
    prefix += source[start:source.index('\n\n', start)] + '\n\n'
    (work / 'builder_wire.lsrk').write_text(prefix + (bake / 'tree.lsrk').read_text())
