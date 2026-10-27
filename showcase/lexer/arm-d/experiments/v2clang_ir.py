#!/usr/bin/env python3
"""Untrusted, fail-closed scalar fragment Repr reader and mechanical C producer.

@ref LLP 0002.003#34-producers — this experiment supplies no proof or receipt.
@ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — retain explicit checks and bit widths.
"""
import copy
import json
import re
import sys


ARITY = {
    'Ty.int': 3, 'Value.bool': 1, 'Value.bits': 2,
    'Expr.local': 1, 'Expr.lit': 1, 'Expr.len': 1, 'Expr.unary': 3,
    'Expr.binary': 4, 'Expr.andThen': 2, 'Expr.orElse': 2, 'Expr.boolNot': 1,
    'Expr.cast': 3, 'Expr.inRange': 4, 'Expr.safe': 6,
    'Origin.invariant': 1, 'Check.guard': 2, 'Check.fact': 3,
    'Param.value': 1, 'Param.inout': 1, 'Param.buffer': 1,
    'CallArg.value': 1, 'CallArg.inout': 1, 'CallArg.buffer': 1,
    'Stmt.assign': 2, 'Stmt.seq': 2, 'Stmt.guard': 3, 'Stmt.fact': 1,
    'Stmt.invariant': 1, 'Stmt.checkAccess': 5, 'Stmt.load': 5,
    'Stmt.store': 5, 'Stmt.ite': 4, 'Stmt.while': 4, 'Stmt.call': 4, 'Stmt.ret': 1,
}
ZERO = {'Ty.bool', 'Ty.lane128', 'Stmt.skip', 'Stmt.breakLoop', 'Stmt.continueLoop'}
ZERO |= {f'{k}.{v}' for k, vs in {
    'Width': ['w8', 'w16', 'w32', 'w64'], 'Signedness': ['signed', 'unsigned'],
    'SourceKind': ['machine', 'size', 'i53'], 'Origin': ['source', 'entry'],
    'BinOp': ['add', 'sub', 'mul', 'div', 'rem', 'and', 'or', 'xor', 'shl', 'shr',
              'eq', 'ne', 'lt', 'le', 'gt', 'ge'],
    'UnOp': ['neg', 'not', 'ctz', 'clz'],
}.items() for v in vs}


class Reader:
    def __init__(self, source):
        pattern = r'\s+|"(?:\\.|[^"\\])*"|0x[0-9a-fA-F]+#\d+|[0-9]+|[A-Za-z_$][\w.$]*|:=|[-{}\[\](),]'
        self.tokens = []
        pos = 0
        for m in re.finditer(pattern, source):
            assert not source[pos:m.start()].strip(), source[pos:m.start()]
            if not m[0].isspace():
                self.tokens.append(m[0])
            pos = m.end()
        assert not source[pos:].strip()
        self.i = 0

    def pop(self, expected=None):
        value = self.tokens[self.i]
        self.i += 1
        assert expected is None or value == expected, (expected, value, self.i)
        return value

    def value(self):
        token = self.pop()
        if token == '(':
            value = self.value()
            self.pop(')')
            return value
        if token == '[':
            value = []
            while self.tokens[self.i] != ']':
                value.append(self.value())
                if self.tokens[self.i] != ']':
                    self.pop(',')
            self.pop(']')
            return value
        if token == '{':
            value = {}
            while self.tokens[self.i] != '}':
                key = self.pop()
                self.pop(':=')
                assert key not in value
                value[key] = self.value()
                if self.tokens[self.i] != '}':
                    self.pop(',')
            self.pop('}')
            return value
        if token.startswith('"'):
            return json.loads(token)
        if token == '-':
            return -self.value()
        if token.startswith('0x'):
            return int(token.split('#')[0], 16)
        if token.isdigit():
            return int(token)
        if token in ('true', 'false'):
            return token == 'true'
        assert token.startswith('Validator.Showcase.FragmentV1.'), token
        tag = token.removeprefix('Validator.Showcase.FragmentV1.')
        assert tag in ARITY or tag in ZERO, tag
        return [tag] + [self.value() for _ in range(ARITY.get(tag, 0))]


def read(path):
    sys.setrecursionlimit(30000)
    reader = Reader(path.read_text())
    result = reader.value()
    assert reader.i == len(reader.tokens)
    return result


def tag(value):
    return value[0].split('.')[-1]


def ctype(ty):
    if ty[0] == 'Ty.bool':
        return 'bool'
    assert ty[0] == 'Ty.int', ty
    return ('int' if tag(ty[2]) == 'signed' else 'uint') + tag(ty[1])[1:] + '_t'


def width(ty):
    assert ty[0] == 'Ty.int', ty
    return int(tag(ty[1])[1:])


def ident(name):
    return 'v_' + ''.join(c if c.isalnum() else '_%02x_' % ord(c) for c in name)


def integer_literal(n):
    # -9223372036854775808 is parsed as unary minus on an unsigned literal
    # by clang. Build negative bounds from a representable signed magnitude.
    return f'(-{abs(n)-1}LL - 1)' if n < 0 else f'{n}ULL'


def make_frozen(v2, ident_table, emit_flat):
    """Both archived controls contain unchanged constructor trees for these functions."""
    p = copy.deepcopy(v2)
    for i, f in enumerate(p['functions']):
        if f['name'] in ('emit', 'scan_line', 'lex_spans'):
            p['functions'][i] = copy.deepcopy(next(g for g in ident_table['functions'] if g['name'] == f['name']))
        elif f['name'] == 'ident_end':
            p['functions'][i] = copy.deepcopy(next(g for g in emit_flat['functions'] if g['name'] == f['name']))
    return p


def sequence(stmts):
    result = ['Stmt.skip']
    for s in reversed(stmts):
        result = ['Stmt.seq', s, result]
    return result


def inline_v2(program):
    """Port ShapeRewrite.inlineFn/returnsTo; no tables or extra cleanup."""
    p = copy.deepcopy(program)
    callees = {f['name']: f for f in program['functions'] if f['name'] in ('emit', 'ident_end', 'punct')}

    def returns_to(dst, s, continuation):
        k, a = tag(s), s[1:]
        if k == 'ret':
            assert len(dst) == len(a[0])
            return sequence([['Stmt.assign', n, e] for n, e in zip(dst, a[0])])
        if k == 'seq':
            return returns_to(dst, a[0], returns_to(dst, a[1], continuation))
        if k == 'ite':
            return ['Stmt.ite', a[0], a[1], returns_to(dst, a[2], continuation), returns_to(dst, a[3], continuation)]
        return ['Stmt.seq', s, continuation]

    def inline(s):
        k, a = tag(s), s[1:]
        if k == 'seq':
            return ['Stmt.seq', inline(a[0]), inline(a[1])]
        if k == 'ite':
            return ['Stmt.ite', inline(a[0]), a[1], inline(a[2]), inline(a[3])]
        if k == 'while':
            return ['Stmt.while', inline(a[0]), a[1], a[2], inline(a[3])]
        if k != 'call' or a[1] not in callees:
            return s
        dst, name, args, _ = a
        fn = callees[name]
        prefix = lambda n: '$inl/' + name + '/' + n
        aliases, buffers, setup = {}, {}, []
        assert len(fn['params']) == len(args)
        for formal, actual in zip(fn['params'], args):
            kind = tag(formal)
            assert kind == tag(actual)
            if kind == 'value':
                setup.append(['Stmt.assign', prefix(formal[1]), actual[1]])
            elif kind == 'inout':
                assert len(formal[1]) == len(actual[1])
                aliases.update(zip(formal[1], actual[1]))
            else:
                buffers[formal[1]['name']] = actual[1]
        names = lambda n: aliases.get(n, prefix(n))
        bufs = lambda n: buffers.get(n, n)

        def rename(x):
            if isinstance(x, dict):
                return {k: rename(v) for k, v in x.items()}
            if not isinstance(x, list) or not x:
                return x
            if not isinstance(x[0], str) or '.' not in x[0]:
                return [rename(v) for v in x]
            t, a = x[0], x[1:]
            if t == 'Expr.local':
                return [t, names(a[0])]
            if t in ('Expr.len', 'CallArg.buffer'):
                return [t, bufs(a[0])]
            if t == 'CallArg.inout':
                return [t, list(map(names, a[0]))]
            if t == 'Stmt.assign':
                return [t, names(a[0]), rename(a[1])]
            if t == 'Stmt.load':
                return [t, names(a[0]), bufs(a[1]), rename(a[2]), a[3], a[4]]
            if t in ('Stmt.store', 'Stmt.checkAccess'):
                return [t, bufs(a[0]), rename(a[1]), a[2], rename(a[3]), a[4]]
            if t == 'Stmt.call':
                return [t, list(map(names, a[0])), a[1], rename(a[2]), a[3]]
            return [t] + [rename(v) for v in a]

        return sequence(setup + [returns_to(dst, rename(fn['body']), ['Stmt.skip'])])

    for fn in p['functions']:
        if fn['name'] not in ('scan_line', 'lex_spans'):
            continue
        for name, callee in callees.items():
            indirect = {n for x in callee['params'] if tag(x) == 'inout' for n in x[1]}
            for d in callee['locals']:
                if d['name'] not in indirect:
                    fn['locals'].append({**d, 'name': '$inl/'+name+'/'+d['name'], 'root': '$inl/'+name+'/'+d['root']})
        fn['body'] = inline(fn['body'])
    return p


class Producer:
    def __init__(self, program):
        self.p = program
        self.functions = {f['name']: f for f in program['functions']}
        self.structs = {}
        self.groups = {}
        # Preserve the emitter's record ABI. Scalar locals remain ordinary C
        # locals; groups whose addresses are passed use the same record object.
        for f in program['functions']:
            groups = {}
            for d in f['locals']:
                if '.' in d['name']:
                    groups.setdefault(d['root'], []).append(d)
            self.groups[f['name']] = groups
            for ds in groups.values():
                key = tuple((d['name'].rsplit('.', 1)[1], ctype(d['ty'])) for d in ds)
                self.structs.setdefault(key, 'record' + str(len(self.structs)))
        self.returns = {}
        self.safety = {}
        for f in program['functions']:
            key = tuple(ctype(t) for t in f['results'])
            if len(key) > 1:
                self.returns.setdefault(key, 'result' + str(len(self.returns)))

    def result_type(self, f):
        key = tuple(ctype(t) for t in f['results'])
        return self.returns[key] if len(key) > 1 else key[0] if key else 'uint8_t'

    def group_type(self, ds):
        key = tuple((d['name'].rsplit('.', 1)[1], ctype(d['ty'])) for d in ds)
        return self.structs[key]

    def setup(self, f):
        self.f = f
        self.types = {d['name']: d['ty'] for d in f['locals']}
        self.vars = {d['name']: ident(d['name']) for d in f['locals']}
        self.buffers = {c['name']: ('u8', False, ident(c['name'])) for c in self.p['constants']}
        self.declarations = []
        self.formals = []
        grouped = set()
        params = set()
        indirect_roots = set()
        for p in f['params']:
            k, x = tag(p), p[1]
            if k == 'buffer':
                n, layout, writable = x['name'], x['layout'], x['writable']
                self.buffers[n] = (layout, writable, ident(n))
                self.formals.append(('list_' + layout + ' *' if writable else 'view_u8 ') + ident(n))
            elif k == 'value':
                self.formals.append(ctype(self.types[x]) + ' ' + ident(x))
                params.add(x)
            elif k == 'inout':
                params.update(x)
                if len(x) == 1:
                    self.formals.append(ctype(self.types[x[0]]) + ' *' + ident(x[0]))
                    self.vars[x[0]] = '(*' + ident(x[0]) + ')'
                else:
                    ds = [next(d for d in f['locals'] if d['name'] == n) for n in x]
                    root = ds[0]['root']
                    assert all(d['root'] == root for d in ds)
                    assert ds == self.groups[f['name']][root]
                    self.formals.append(self.group_type(ds) + ' *' + ident(root))
                    indirect_roots.add(root)
            else:
                raise ValueError(p)
        for root, ds in self.groups[f['name']].items():
            indirect = root in indirect_roots
            if not indirect:
                self.declarations.append(self.group_type(ds) + ' ' + ident(root) + ';')
            for d in ds:
                grouped.add(d['name'])
                self.vars[d['name']] = ident(root) + ('->' if indirect else '.') + ident(d['name'].rsplit('.', 1)[1])
        for d in f['locals']:
            if d['name'] not in grouped | params:
                self.declarations.append(ctype(d['ty']) + ' ' + self.vars[d['name']] + ';')

    def signature(self, f):
        self.setup(f)
        return 'static ' + self.result_type(f) + ' f_' + f['name'] + '(' + ', '.join(self.formals) + ')'

    def expr_type(self, e):
        k = tag(e)
        if k == 'local':
            return self.types[e[1]]
        if k == 'lit':
            return ['Ty.bool'] if tag(e[1]) == 'bool' else ['Ty.int', e[1][1], ['Signedness.unsigned'], ['SourceKind.machine']]
        if k == 'len':
            return ['Ty.int', ['Width.w64'], ['Signedness.unsigned'], ['SourceKind.machine']]
        if k == 'cast':
            return ['Ty.int', e[1], e[2], ['SourceKind.machine']]
        if k in ('andThen', 'orElse', 'boolNot', 'safe', 'inRange'):
            return ['Ty.bool']
        if k == 'binary':
            return ['Ty.bool'] if tag(e[1]) in ('eq', 'ne', 'lt', 'le', 'gt', 'ge') else self.expr_type(e[3])
        raise ValueError(e)

    def interpreted(self, e, sign, wide=False):
        ty = self.expr_type(e)
        if ty[0] == 'Ty.bool':
            return self.expr(e)
        cast = ('int' if tag(sign) == 'signed' else 'uint') + str(width(ty)) + '_t'
        value = '((' + cast + ')(' + self.expr(e) + '))'
        return '((__int128)' + value + ')' if wide else value

    def expr(self, e):
        k, a = tag(e), e[1:]
        if k == 'local':
            return self.vars[a[0]]
        if k == 'lit':
            return ('true' if a[0][1] else 'false') if tag(a[0]) == 'bool' else str(a[0][2]) + 'ULL'
        if k == 'len':
            _, pointer, n = self.buffers[a[0]]
            return n + ('->' if pointer else '.') + 'len'
        if k in ('andThen', 'orElse'):
            return '(' + self.expr(a[0]) + (' && ' if k == 'andThen' else ' || ') + self.expr(a[1]) + ')'
        if k == 'boolNot':
            return '(!' + self.expr(a[0]) + ')'
        if k == 'cast':
            return '((uint' + tag(a[0])[1:] + '_t)' + self.interpreted(a[2], a[1]) + ')'
        if k == 'inRange':
            value = self.interpreted(a[1], a[0], True)
            return '(' + integer_literal(a[2]) + ' <= ' + value + ' && ' + value + ' <= ' + integer_literal(a[3]) + ')'
        if k in ('binary', 'safe'):
            op, sign, lhs, rhs = a[:4]
            op = tag(op)
            operators = dict(add='+', sub='-', mul='*', div='/', rem='%', shl='<<', shr='>>',
                             eq='==', ne='!=', lt='<', le='<=', gt='>', ge='>=', **{'and': '&', 'or': '|', 'xor': '^'})
            if k == 'safe':
                lo, hi = a[4:]
                w = width(self.expr_type(lhs))
                key = (op, tag(sign), w, lo, hi)
                name = self.safety.setdefault(key, 'safe' + str(len(self.safety)))
                return f'{name}({self.interpreted(lhs, sign)}, {self.interpreted(rhs, sign)})'
            if op in ('add', 'sub', 'mul', 'and', 'or', 'xor', 'shl'):
                # Bit-vector operations wrap; their explicit preceding guard
                # carries source overflow policy. Unsigned C avoids signed UB.
                left, right = self.expr(lhs), self.expr(rhs)
                w = width(self.expr_type(lhs))
                return f'((uint{w}_t)((uint64_t)({left}) {operators[op]} (uint64_t)({right})))'
            return '(' + self.interpreted(lhs, sign) + ' ' + operators[op] + ' ' + self.interpreted(rhs, sign) + ')'
        raise ValueError(e)

    def access(self, b, idx, field, check):
        layout, pointer, name = self.buffers[b]
        assert tag(check) in ('guard', 'fact')
        value = self.expr(idx)
        # Native C's checked lvalue uses lsr_index; facts are not turned into
        # optimizer assumptions. Rechecking facts is conservative and calibrated.
        index = f'lsr_index({value}, {name}{"->" if pointer else "."}len)'
        value = f'{name}{"->" if pointer else "."}ptr[{index}]'
        return value if layout == 'u8' else value + '.' + ident(field)

    def statement(self, s, depth=1):
        k, a = tag(s), s[1:]
        pad = '    '*depth
        line = lambda text: [pad + text]
        if k in ('skip', 'fact', 'invariant'):
            # Logical annotations are proof obligations, as in the C emitter;
            # never use __builtin_assume for them.
            return []
        if k == 'seq':
            return self.statement(a[0], depth) + self.statement(a[1], depth)
        if k == 'assign':
            return line(self.vars[a[0]] + ' = ' + self.expr(a[1]) + ';')
        if k == 'guard':
            site = a[1]
            location = f'{site["file"]}:{site["line"]}:{site["column"]}'
            return line(f'if (!({self.expr(a[0])})) lsr_trap({json.dumps(a[2])}, {json.dumps(location)});')
        if k == 'checkAccess':
            _, pointer, name = self.buffers[a[0]]
            return line(f'(void)lsr_index({self.expr(a[1])}, {name}{"->" if pointer else "."}len);')
        if k == 'load':
            return line(self.vars[a[0]] + ' = ' + self.access(a[1], a[2], a[3], a[4]) + ';')
        if k == 'store':
            return line(self.access(a[0], a[1], a[2], a[4]) + ' = ' + self.expr(a[3]) + ';')
        if k == 'ite':
            return (self.statement(a[0], depth) + line('if (' + self.expr(a[1]) + ') {')
                    + self.statement(a[2], depth+1) + line('} else {')
                    + self.statement(a[3], depth+1) + line('}'))
        if k == 'while':
            return (line('while (true) {') + self.statement(a[0], depth+1)
                    + ['    '*(depth+1) + 'if (!(' + self.expr(a[1]) + ')) break;']
                    + self.statement(a[3], depth+1) + line('}'))
        if k in ('breakLoop', 'continueLoop'):
            return line('break;' if k == 'breakLoop' else 'continue;')
        if k == 'ret':
            if not a[0]:
                return line('return 0;')
            values = [self.expr(x) for x in a[0]]
            return line('return ' + (values[0] if len(values) == 1 else '(' + self.result_type(self.f) + '){' + ', '.join(values) + '}') + ';')
        if k == 'call':
            dst, fn, args, _ = a
            actual = []
            for arg in args:
                kind, x = tag(arg), arg[1]
                if kind == 'value':
                    actual.append(self.expr(x))
                elif kind == 'buffer':
                    actual.append(self.buffers[x][2])
                elif kind == 'inout':
                    if len(x) == 1:
                        actual.append('&' + self.vars[x[0]])
                    else:
                        base = self.vars[x[0]]
                        root = base.rsplit('->' if '->' in base else '.', 1)[0]
                        assert all(self.vars[n].startswith(root) for n in x)
                        actual.append(root if '->' in base else '&' + root)
                else:
                    raise ValueError(arg)
            call = 'f_' + fn + '(' + ', '.join(actual) + ')'
            if len(dst) < 2:
                return line((self.vars[dst[0]] + ' = ' if dst else '(void)') + call + ';')
            ret = self.result_type(self.functions[fn])
            return (line('{ ' + ret + ' result = ' + call + ';')
                    + [pad + f'  {self.vars[n]} = result.f{i};' for i, n in enumerate(dst)] + line('}'))
        raise ValueError(s)

    def produce(self, runtime):
        out = [runtime, '\n/* UNVERIFIED mechanical fragment-v1 translation. */']
        for layout in self.p['layouts']:
            name = layout['name']
            if name != 'u8':
                out.append('typedef struct {' + ' '.join(ctype(f['ty']) + ' ' + ident(f['name']) + ';' for f in layout['fields']) + '} ' + name + ';')
                out.append(f'_Static_assert(sizeof({name}) == {layout["stride"]}, "layout");')
                for f in layout['fields']:
                    out.append(f'_Static_assert(__builtin_offsetof({name}, {ident(f["name"])}) == {f["offset"]}, "field");')
            out.append('typedef struct {' + ('uint8_t' if name == 'u8' else name) + ' *ptr; uint64_t len, cap;} list_' + name + ';')
        out.append('typedef struct {uint8_t *ptr; uint64_t len;} view_u8;')
        for fields, name in self.structs.items():
            out.append('typedef struct {' + ' '.join(ty + ' ' + ident(n) + ';' for n, ty in fields) + '} ' + name + ';')
        for types, name in self.returns.items():
            out.append('typedef struct {' + ' '.join(ty + f' f{i};' for i, ty in enumerate(types)) + '} ' + name + ';')
        for c in self.p['constants']:
            out.append('static uint8_t ' + ident(c['name']) + '_data[] = {' + ','.join(map(str, c['bytes'])) + '};')
            out.append('static const view_u8 ' + ident(c['name']) + ' = {' + ident(c['name']) + '_data, ' + str(len(c['bytes'])) + '};')
        safety_position = len(out)
        out.extend(self.signature(f) + ';' for f in self.p['functions'])
        for f in self.p['functions']:
            out.append(self.signature(f) + ' {')
            out.extend('    ' + d for d in self.declarations)
            out.extend(self.statement(f['body']))
            out.append('}')
        helpers = []
        for (op, sign, w, lo, hi), name in self.safety.items():
            ty = ('int' if sign == 'signed' else 'uint') + str(w) + '_t'
            params = f'{ty} a, {ty} b'
            if op in ('add', 'sub', 'mul'):
                body = f'{ty} z; if (__builtin_{op}_overflow(a, b, &z)) return false;'
            else:
                # A shift count can have an independent width. Values here
                # are nonnegative; uint64_t keeps every supported count.
                params = f'{ty} a, uint64_t b' if op in ('shl', 'shr') else params
                operators = dict(div='/', rem='%', shl='<<', shr='>>')
                test = 'if (b == 0) return false;' if op in ('div', 'rem') else f'if (b >= {w}) return false;'
                body = test + f' __int128 z = (__int128)a {operators[op]} (__int128)b;'
            body += f' return (__int128){integer_literal(lo)} <= (__int128)z && (__int128)z <= (__int128){integer_literal(hi)};'
            helpers.append(f'static inline bool {name}({params}) {{{body}}}')
        out[safety_position:safety_position] = helpers
        root = self.functions['lex_spans']
        out += ['struct arm_out {size_t ntok, nref, consumed;};',
                'struct arm_out arm_c_O3(const uint8_t *src, size_t n, Token *toks, size_t cap, Refusal *refs) {',
                '    Level level_storage[5794], saved_storage[5794];',
                '    list_Level levels = {level_storage,5794,5794}, saved = {saved_storage,5794,5794};',
                '    list_Token tokens = {toks,cap,cap}; list_Refusal refusals = {refs,20,20};',
                '    if (n > 16777214) abort();',
                '    ' + self.result_type(root) + ' out = f_lex_spans((view_u8){(uint8_t*)src,n+64}, n, &tokens, cap, &refusals, &levels, &saved);',
                '    return (struct arm_out){out.f0,out.f1,out.f2};', '}']
        return '\n'.join(out) + '\n'
