"""Supply the bake group's wire operations with their ordinary private helpers."""


def stage_bake(cli, work):
    bake = cli / 'bake'
    source = (bake / 'vendor/analysis/common.lsrk').read_text()
    prefix = 'from "text.lsrk" import base_validate\n'
    prefix += next(line for line in source.splitlines() if line.startswith('const PA_FULL:')) + '\n'
    for name in ('pa_byte', 'pa_word', 'pa_add'):
        start = source.index('fn ' + name + '(')
        prefix += source[start:source.index('\n\n', start)] + '\n\n'
    for name in ('memo', 'catalog', 'members'):
        prefix += (bake / (name + '.lsrk')).read_text() + '\n'
    (work / 'bake_wire.lsrk').write_text(prefix)
