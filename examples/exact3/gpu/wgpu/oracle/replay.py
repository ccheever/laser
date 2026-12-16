"""Build the actual K input for a complete replay or one module's fast pass."""
from pathlib import Path
import re
import shutil


def modules(scratch):
    for name in ('types','queue_types','job_types','canvas_types','window_types'):
        shutil.copy(name+'.lsrk', scratch)
    for name in ('number.lsrk','fields.lsrk'):
        shutil.copy(Path('vendor/base/007')/name, scratch)


def assemble(paths=None):
    parts = [Path(f).read_text() for f in paths or Path('order').read_text().split()]
    imports = [line for s in parts for line in s.splitlines() if line.startswith('from ')]
    return '\n'.join(imports+[re.sub('^from .*$', '', s, flags=re.M) for s in parts])


def program(impl, lines, focused=False):
    tests = [block for block in Path('oracle/private.lsrk').read_text().split('\n\n')
             if all(('fn '+n+'(') in impl or ('fn '+n+'(') in block
                    for n in re.findall(r'(?<!test_)\b(wg_\w+)\(',block))]
    if not focused:
        tests.extend(p.read_text() for p in sorted(Path('repro').glob('*.lsrk')))
    for i in range(0,len(lines),24):
        tests.append(f'pub fn test_wg_{i}() -> bool:')
        tests.extend(f'\tif not ({line}): return false' for line in lines[i:i+24])
        tests.append('\treturn true')
    return impl+'\n'+'\n'.join(tests)+'\n'


def recorded(file=None):
    lines = [v for name in ('vectors','products','batches')
             for v in Path('oracle/'+name+'.txt').read_text().splitlines()]
    if not file:
        return program(assemble(), lines)
    impl = Path(file).read_text()
    names = set(re.findall(r'pub fn (wg_\w+)',impl))
    text = 'vendor/base/007/text.lsrk'
    if file == 'execute.lsrk':
        impl += '\n'+Path('vendor/device/types.lsrk').read_text()+'\n'+Path(text).read_text()
    if file == 'attachments.lsrk':
        impl += '\n'+Path(text).read_text()
        names.update(['wg_check_reason','wg_check_setup'])
    if file == 'platform.lsrk':
        impl = Path('attachments.lsrk').read_text()+'\n'+Path(text).read_text()+'\n'+impl
        names.update(['wg_check_platform','wg_check_example'])
    if file in ('diagnostic.lsrk','submit.lsrk'):
        paths = ['vendor/device/types.lsrk', text, 'execute.lsrk', file]
        if file == 'diagnostic.lsrk':
            paths.extend(['escape_data.lsrk','attachments.lsrk'])
            names.update(['wg_check_diagnostic','wg_check_quote'])
        impl = assemble(paths)
    if file == 'lib.lsrk':
        names.add('wg_cancel_trace')
    return program(impl, [v for v in lines if v.split('(')[0] in names], True)
