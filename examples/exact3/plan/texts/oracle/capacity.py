"""Add entry counters to a private C translation for the fault experiment."""
from replay import src
import re
import os

def prepare(work, abi, module, suite=False):
    names = sorted(n for path in src.glob('*.lsrk')
                   for n in re.findall(r'^(?:pub )?fn (\w+)\(', path.read_text(), re.M))
    code = (abi/(module+'.c')).read_text()
    assert set(re.findall(r'\blaser_arena_push\w*\(',code)) == {
        'laser_arena_push_sized(', 'laser_arena_push_u8('}
    ids = {name:i for i,name in enumerate(names)}
    pending = set(names)

    def mark(match):
        name = match[1]
        if name not in ids:
            return match[0]
        pending.remove(name)
        counter = ' pieces++;' if name=='plan_texts_piece' else ''
        return match[0]+counter+f' visited[{ids[name]}]=1;'

    code = re.sub(r'(?m)^(?:static )?uint32_t laser_(\w+)\(.*\) \{$', mark, code)
    assert not pending, pending
    prefix = 'static const char *functions[] = {' + ','.join('"'+n+'"' for n in names)+'};\n'
    (work/'observed.c').write_text(prefix+f'static unsigned char visited[{len(names)}];\n'+code)
    return [os.environ.get('CC', 'cc'), '-std=c11', '-ffp-contract=off',
            *(['-DK_SUITE'] if suite else []), '-I', abi, '-I', work,
            src/'oracle/capacity.c', '-lm', '-o', 'capacity']
