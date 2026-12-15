"""Supplement the three-arm corpus with a larger Wasm comparison."""
import random

rng = random.Random(1196)
def val(depth):
    if depth < 1:
        return rng.choice('0 1 true false 2s x y "abc" none ?'.split())
    a = val(depth - 1)
    b = val(depth - 1)
    op = rng.choice('?? + - * / % == != >= < <= > && ||'.split())
    return rng.choice([
        a+' '+op+' '+b, '('+a+')', '['+a+', '+b+']', 'some('+a+')',
        'f('+a+','+b+')', '-'+a, '!'+a, a+' ? '+b+' : 0', a+'.length',
        a+'?.word', a+' is Ok', 'xs.map(x => '+a+')', a+' with { b: '+b+' }',
        'match '+a+' { case A => '+b+', case _ => 0 }'
    ])

for _ in range(500):
    print('0', val(rng.randrange(2, 5)))
tokens = 'x y 1 ? /- case some none _ A [ ] + => | , : ) ( { } is ??'.split()
for _ in range(500):
    print('0', ' '.join(rng.choices(tokens, k=7)))
for depth in (62, 63, 64, 65):
    print('0', '(' * depth + '1' + ')' * depth)
    print('0', '!' * depth + 'x')
for depth in (98, 99, 100, 101):
    print('0', '1+' * depth + '2')
    print('0', 'a' + '.b' * depth)
