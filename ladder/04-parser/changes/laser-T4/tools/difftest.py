#!/usr/bin/env python3
"""Differential test: runs the original program (.baseline/out/main-c, built from
.baseline/exact_lexer) and out/main-c on many inputs and reports any difference in
stdout, stderr or exit code. Run from the repository root: python3 -I tools/difftest.py
(SEED=n picks the fuzz seed)."""
import os, re, random, subprocess, sys
root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
os.chdir(root)
OLD, NEW = '.baseline/out/main-c', 'out/main-c'
cases = []

# 1. inputs of the golden tests
g = open('exact_lexer/goldens.lsr').read()
for m in re.finditer(r'dump\("((?:[^"\\]|\\.)*)"\)', g):
    cases.append(bytes(m.group(1), 'utf-8').decode('unicode_escape').encode('latin-1').decode('utf-8'))

# 2. hand-written edge cases
pad = ' ' * 300
E = [
 'fn f(a: number): number = a\n',
 'fn f(a: number): number = a',
 '',
 '\n\n',
 'fn f(a: number): number = ' + pad + 'a + 1\n',
 'fn f(abcdefghijklmnop: number): number = abcdefghijklmnop + abcdefghijklmnop * 2\n',
 'fn f(a: number): text = "x\\"y\\\\z\\n\\t\\$\\`" + "é漢字😀" + "\t"\n',
 'fn f(a: number): text = `a${a}b${"}"}c\\n\\${d` + `${`in${a}`}`\n',
 'fn f(a: number): number = 2.5e2 + 1.5 + 0.1 + 123456789012345678 + 007 + 1e-7 + 3.14159 + 1e15 + 1e16 + 9007199254740993\n',
 'fn f(a: number): number = 1e400\n',
 'fn f(a: number): number = ' + '9' * 400 + '\n',
 'fn f(a: number): number = 99999999999999999999999.5\n',
 'fn f(a: number): number = a @ b\n',
 'x = [ @\n' * 25,
 'fn f(a: number): number = "unterminated\n',
 'fn f(a: number): number = `unterminated\n',
 'fn f(a: number): number = "bad \\q escape"\n',
 'fn f(a: number): number = `bad \\q escape`\n',
 'fn f(a: number): number = `x${a +}`\n',
 'fn f(a: number): number = `x${a b}`\n',
 'fn f(a: number): number = `x${"str"}y${a ? 1 : 2}`\n',
 'fn f(a: number): number = ' + '(' * 120 + 'a' + ')' * 120 + '\n',
 'fn f(a: number): number = ' + '-' * 120 + 'a\n',
 'fn f(a: number): number = ' + ' + '.join(['a'] * 300) + '\n',
 'fn f(a: number, a: number): number = a\n',
 'fn f(a: enum<"x", "y\\"z">, b: option<number[]>[], c: list<number>): number = a\n',
 'fn f(a: enum<"x", 3>): number = a\n',
 'fn f(xs: number[]): number = xs.map((x, i) => x + i).filter(() => true).at(0).length + xs.trim().length\n',
 'fn f(xs: number[]): number = g(a = 1, b = xs, 3, when = 2)\n',
 'fn f(o: option<number>): number = match o { case some(v) => v + 1, case none => 0, }\n',
 'fn f(o: option<number>): number = match o { case some(v) => v, case none => v }\n',
 'fn f(o: number): number = some(o).x.y.z\n',
 'fn f(o: number): number = o.x.frob()\n',
 'fn f(o: number): number = #fff + #ffff + #1f9d62 + #1f9d62ff + #12\n',
 'fn f(o: number): number = -webkit-foo\n',
 'fn f(a: number): number = a\n  ? 1\n  : 2\n',
 'fn f(a: number): number = (a\n  ? 1\n  : 2)\n',
 'fn f(a: number): number = [\n  a,\n  b\n]\n',
 'fn f(a: number): number = [\n  a,\nfn g(b: number): number = b\n',
 'component A\n  child\n      aria-label = "hello"\n      font-size = 2.5e2\n    grand\n      color = #1f9d62\n',
 'fn f(a: number): number = a\r\n',
 '\tfn f(a: number): number = a\n',
 'fn f(a: number): number = a\n  b\n c\n',
 'fn f(a: number): number = a // comment\n// another\n',
 'fn f(a: number): number = a ?? 1\n',
 'fn f(a: number): number = a?.b\n',
 'fn f(a: number): number = a === 1 || a !== 2\n',
 'fn f(a: number): number = a == 1 and not a or a != 2 && !a\n',
 'fn f(a: number): number = xs[0]\n',
 'fn f(a: number): number = xs [0]\n',
 'fn f(a: number): number = [...xs]\n',
 'fn f(a: number): number = {a}\n',
 'fn f(a: number): number = x => x\n',
 'fn f(a: number): number = g(x => x)\n',
 'fn f(a: number): number = g(x => x y)\n',
 'fn f(a: number): number = true(1) + none + some + false\n',
 'fn f(a: number): number = some(a, 2)\n',
 'fn f(a: number): number = trim(a) + length(a, b)\n',
 'fn f(fn: number): number = a\n',
 'fn f(a: number): number = a\nfn g(b: number): number = b\n',
 'fn f(a: number): number = a b\n',
 'fn (a: number): number = a\n',
 'fn f(a: number) number = a\n',
 'fn f(a number): number = a\n',
 'fn f(a: number): number = `${a}${a}${a}` + `` + `plain`\n',
 'fn f(a: number): number = a + 1 * 2 - 3 / 4 % 5 < 6 <= 7 > 8 >= 9\n',
 'fn f(a: number): number = "' + 'x' * 70000 + '"\n',
 'fn f(' + ', '.join(f'p{i}: number' for i in range(300)) + '): number = ' + ' + '.join(f'p{i}' for i in range(300)) + '\n',
]
cases += E

# 3. random token soup and random valid-ish expressions
rnd = random.Random(int(os.environ.get('SEED', '1234')))
atoms = ['a', 'b', 'xs', 'x', 'v', 'o', '1', '2.5', '0', '"s"', '"e\\n"', '`t${a}`', 'true', 'false', 'none', 'some(a)', 'f(a, b)', 'xs.map(x => x + 1)', 'xs.at(0)', 'a.length', '#abc', '[a, b]', '[]', '(a)', 'longname_here', 'é']
ops = ['+', '-', '*', '/', '%', '==', '!=', '<', '<=', '>', '>=', '&&', '||', 'and', 'or', '?', ':', '.', ',', '(', ')', '[', ']', '=>', '!', 'not', '{', '}', '$', '@', '\n  ', '`', '"']
def expr(d):
    if d <= 0 or rnd.random() < 0.3:
        return rnd.choice(atoms)
    k = rnd.random()
    if k < 0.4: return expr(d-1) + ' ' + rnd.choice(['+', '*', '-', '==', '<', 'and', '||']) + ' ' + expr(d-1)
    if k < 0.5: return expr(d-1) + ' ? ' + expr(d-1) + ' : ' + expr(d-1)
    if k < 0.6: return 'match ' + expr(d-1) + ' { case some(v) => ' + expr(d-1) + ', case none => ' + expr(d-1) + ' }'
    if k < 0.7: return '`p${' + expr(d-1) + '}q`'
    if k < 0.8: return 'g(' + ', '.join(expr(d-1) for _ in range(rnd.randint(0, 3))) + ')'
    if k < 0.9: return '(' + ', '.join(rnd.choice(['x', 'y']) for _ in range(rnd.randint(0, 2))) + ') => ' + expr(d-1)
    return '-' + expr(d-1)
for i in range(300):
    cases.append('fn f(a: number, b: text, xs: number[], o: option<number>): number = ' + ' ' * rnd.choice([0, 0, 200, 260]) + expr(4) + '\n')
for i in range(300):
    toks = [rnd.choice(atoms + ops) for _ in range(rnd.randint(1, 25))]
    cases.append('fn f(a: number): number = ' + ' '.join(toks) + '\n')

for i in range(400):
    lines = []
    for j in range(rnd.randint(1, 6)):
        ind = ' ' * rnd.choice([0, 0, 2, 4, 3, 6])
        if rnd.random() < 0.1: ind = '\t' + ind
        lines.append(ind + ' '.join(rnd.choice(atoms + ops + ['fn', 'component', 'x =', '//c', '-webkit-y =']) for _ in range(rnd.randint(0, 8))))
    cases.append(rnd.choice(['fn f(a: number): number = ', '', 'component A\n']) + '\n'.join(lines) + rnd.choice(['\n', '', '\n\n']))
os.makedirs('out/difftest', exist_ok=True)
bad = 0
for n, c in enumerate(cases):
    path = f'out/difftest/c{n}.exact'
    with open(path, 'w') as f: f.write(c)
    outs = []
    for b in (OLD, NEW):
        r = subprocess.run([b], env=dict(os.environ, LEXER_INPUT=path), capture_output=True)
        outs.append((r.returncode, r.stdout, r.stderr))
    if outs[0] != outs[1]:
        bad += 1
        if bad <= 8:
            print('MISMATCH', path, repr(c[:120]))
            for (rc, o, e), name in zip(outs, ('old', 'new')):
                print(f'  {name}: rc={rc} out={o[:300]!r} err={e[:200]!r}')
print(f'{len(cases)} cases, {bad} mismatches')
