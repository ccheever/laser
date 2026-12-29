"""Local-only transformations; never persist or print the application's source.

@ref LLP 0068.033#common-test — executable arithmetic, control flow and shared-helper edits.
"""
import re


def change(original, family, number, mixed=False):
    def declaration(name):
        pattern = re.compile(r'(?m)^(?:pub |inline )?fn ' + re.escape(name) + r'\b[^\n]*\n(?:(?:\t[^\n]*|)\n)*')
        m = pattern.search(original)
        if not m:
            raise ValueError('missing declared workload function')
        return m
    target = declaration('put' if family == 'helper' else 's_num_text')
    body = target[0]
    value = number // 4 + 1 if mixed else number + 1
    op = ('+%', '-%', '^', '|')[number % 4] if mixed else '+%'
    if family == 'arithmetic':
        body, count = re.subn(r'(?m)^(\tlet point\s*=\s*)([^\n]+)', lambda m: m[1] + '(' + m[2].split('//')[0].rstrip() + f') {op} i32({value})', body, count=1)
    elif family == 'predicate':
        conditions = list(re.finditer(r'(?m)^(\tif )([^:\n]+)(:)', body))
        if len(conditions) < 2:
            raise ValueError('missing predicate workload')
        m = conditions[1]
        join = ('or', 'and', 'or', 'and')[number % 4] if mixed else 'or'
        comparison = ('>', '<', '==', '!=')[number % 4] if mixed else '>'
        bound = '-' if mixed and number % 4 in (1, 3) else ''
        body = body[:m.start()] + m[1] + '(' + m[2] + f') {join} x {comparison} {bound}f64({value})' + m[3] + body[m.end():]
        count = 1
    elif family == 'helper':
        body, count = re.subn(r'(?m)^(\t\t[^\n=]+\]\s*=\s*)([^\n]+)', lambda m: m[1] + f'u8((u32({m[2]}) {op} (i *% {value})) & 255)', body, count=1)
    else:
        raise ValueError('unknown edit family')
    if count != 1 or body == target[0]:
        raise ValueError('edit did not alter ordinary code')
    return original[:target.start()] + body + original[target.end():]
