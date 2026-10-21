"""Build tiny payloads and independent integer/state fixtures; no Fire frontend."""
import json
import os
import re
from pathlib import Path
import struct

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / 'generated'
OUT.mkdir(exist_ok=True)
KINDS = ['kernel', 'reducer', 'heavy', 'batch']


def bytecode(kind, version):
    ops, labels, fixups = [], {}, []
    def op(code, a=0, b=0, c=0, imm=0):
        ops.append([code, a, b, c, imm])
    def label(name):
        labels[name] = len(ops)
    def jump(code, reg, name):
        fixups.append((len(ops), name))
        op(code, reg)
    for reg, value in [(2, version), (3, 0), (5, 0), (10, 0),
                       (12, 1), (13, 65535), (14, 1073741823), (15, 33),
                       (16, 17), (17, 3), (18, 63)]:
        op(0, reg, imm=value)
    op(4, 4, 0, 13)
    label('loop')
    op(6, 6, 5, 1)
    jump(9, 6, 'end')
    op(3, 4, 4, 15)
    op(5, 4, 4, 5)
    op(4, 4, 4, 13)
    op(4, 6, 4, 12)
    jump(9, 6, 'even')
    op(2, 4, 4, 16)
    jump(8, 0, 'merged')
    label('even')
    op(2, 4, 4, 17)
    label('merged')
    op(4, 4, 4, 13)
    if kind == 'reducer':
        op(4, 8, 5, 18)
        op(10, 9, 8)
        op(2, 9, 9, 4)
        op(2, 9, 9, 2)
        op(4, 9, 9, 13)
        op(11, 8, 9)
        op(12, 7, 9, 12)
    elif kind == 'heavy':
        op(12, 7, 4, 12)
    else:
        op(1, 7, 4)
    op(2, 3, 3, 7)
    op(4, 3, 3, 14)
    op(2, 5, 5, 12)
    jump(8, 0, 'loop')
    label('end')
    if kind == 'batch':
        op(12, 3, 3, 1)
    op(13, 3)
    for at, name in fixups:
        ops[at][4] = labels[name]
    return b'FBC1' + struct.pack('<IIII', 1, 1, version, len(ops)) + b''.join(
        struct.pack('<BBBBi', *inst) for inst in ops)


def wasm_function(kind, version):
    body = {
        'kernel': '(local.set $v (local.get $x))',
        'heavy': '(local.set $v (call $host (local.get $x) (i32.const 1)))',
        'batch': '(local.set $v (local.get $x))',
        'reducer': f'''(local.set $idx (i32.shl (i32.and (local.get $i) (i32.const 63)) (i32.const 2)))
          (local.set $v (i32.and (call $add (call $add (i32.load (local.get $idx)) (local.get $x)) (i32.const {version})) (i32.const 65535)))
          (i32.store (local.get $idx) (local.get $v))
          (local.set $v (call $host (local.get $v) (i32.const 1)))''',
    }[kind]
    result = '(local.get $acc)' if kind != 'batch' else '(call $host (local.get $acc) (local.get $n))'
    text = f'''(func (export "{kind}") (param $seed i32) (param $n i32) (result i32)
      (local $x i32) (local $i i32) (local $acc i32) (local $v i32) (local $idx i32) (local $wide i64)
      (local.set $x (i32.and (local.get $seed) (i32.const 65535)))
      (block $done (loop $loop
        (br_if $done (i32.ge_s (local.get $i) (local.get $n)))
        (local.set $x (i32.and (i32.xor (call $mul (local.get $x) (i32.const 33)) (local.get $i)) (i32.const 65535)))
        (if (i32.and (local.get $x) (i32.const 1))
          (then (local.set $x (call $add (local.get $x) (i32.const 17))))
          (else (local.set $x (call $add (local.get $x) (i32.const 3)))))
        (local.set $x (i32.and (local.get $x) (i32.const 65535)))
        {body}
        (local.set $acc (i32.and (call $add (local.get $acc) (local.get $v)) (i32.const 1073741823)))
        (local.set $i (call $add (local.get $i) (i32.const 1)))
        (br $loop))) {result})'''
    if os.environ.get('FIRE_WASM_HELPERS') == '1':
        return text.replace(' (local $wide i64)', '')
    tokens = iter(re.findall(r'"[^"]*"|[()]|[^()\s]+', text))
    def parse():
        token = next(tokens)
        if token != '(':
            return token
        result = []
        while True:
            token = next(tokens)
            if token == ')':
                return result
            if token == '(':
                result.append(parse_inside())
            else:
                result.append(token)
    def parse_inside():
        result = []
        for token in tokens:
            if token == ')':
                return result
            result.append(parse_inside() if token == '(' else token)
        raise ValueError('unterminated WAT')
    def render(node):
        if isinstance(node, str):
            return node
        if node[:2] in [['call', '$add'], ['call', '$mul']]:
            operation = 'add' if node[1] == '$add' else 'mul'
            a, b = render(node[2]), render(node[3])
            return f'(block (result i32) (local.set $wide (i64.{operation} (i64.extend_i32_s {a}) (i64.extend_i32_s {b}))) (if (i32.or (i64.gt_s (local.get $wide) (i64.const 2147483647)) (i64.lt_s (local.get $wide) (i64.const -2147483648))) (then unreachable)) (i32.wrap_i64 (local.get $wide)))'
        return '(' + ' '.join(render(child) for child in node) + ')'
    return render(parse())



def wat(version):
    return '''(module
    (import "host" "cap" (func $host (param i32 i32) (result i32)))
    (memory (export "memory") 1 1)
    (func $add (export "add") (param $a i32) (param $b i32) (result i32) (local $s i64)
      (local.set $s (i64.add (i64.extend_i32_s (local.get $a)) (i64.extend_i32_s (local.get $b))))
      (if (i32.or (i64.gt_s (local.get $s) (i64.const 2147483647)) (i64.lt_s (local.get $s) (i64.const -2147483648))) (then unreachable))
      (i32.wrap_i64 (local.get $s)))
    (func $mul (export "mul") (param $a i32) (param $b i32) (result i32) (local $s i64)
      (local.set $s (i64.mul (i64.extend_i32_s (local.get $a)) (i64.extend_i32_s (local.get $b))))
      (if (i32.or (i64.gt_s (local.get $s) (i64.const 2147483647)) (i64.lt_s (local.get $s) (i64.const -2147483648))) (then unreachable))
      (i32.wrap_i64 (local.get $s)))
    (func (export "oob") (result i32) (i32.load (i32.const 65536)))
    ''' + '\n'.join(wasm_function(k, version) for k in KINDS) + ')\n'


def js(version):
    return '''const state = Array(64).fill(0);
function clearState() { state.fill(0); }
function replaceState(values) { for(let i=0;i<64;i++) state[i]=values[i]; }
function checked(x) { if (!Number.isInteger(x) || x < -2147483648 || x > 2147483647) throw Error('overflow'); return x; }
function add(a,b) { return checked(a+b); }
function mul(a,b) { return checked(a*b); }
function read(i) { if (i<0 || i>=64) throw Error('bounds'); return state[i]; }
function run(kind,seed,n) {
  let x=seed&65535, acc=0;
  for(let i=0;i<n;i++) {
    x=(mul(x,33)^i)&65535;
    x=add(x, (x&1)?17:3)&65535;
    let v=x;
    if(kind==='reducer') { let idx=i&63; v=add(add(read(idx),x),VERSION)&65535; state[idx]=v; v=host(v,1); }
    else if(kind==='heavy') v=host(x,1);
    acc=add(acc,v)&1073741823;
  }
  return kind==='batch'?host(acc,n):acc;
}
'''.replace('VERSION', str(version))


def reference(kind, seed, n, version=1, state=None):
    state = [0]*64 if state is None else list(state)
    x, acc, calls = seed & 65535, 0, 0
    for i in range(n):
        x = ((x*33)^i)&65535
        x = (x+(17 if x%2 else 3))&65535
        value = x
        if kind == 'reducer':
            index = i%64
            value = (state[index]+x+version)%65536
            state[index] = value
            value = value*3+1
            calls += 1
        elif kind == 'heavy':
            value = value*3+1
            calls += 1
        acc = (acc+value)%1073741824
    if kind == 'batch':
        acc = acc*3+n
        calls += 1
    return {'result': acc, 'state': state, 'calls': calls}


for version in [1, 2]:
    (OUT/f'v{version}.wat').write_text(wat(version))
    (OUT/f'v{version}.js').write_text(js(version))
    for kind in KINDS:
        (OUT/f'{kind}-v{version}.fbc').write_bytes(bytecode(kind, version))
fixtures = {f'{kind}/{seed}/{version}': reference(kind, seed, 4096, version)
            for kind in KINDS for seed in [1, 1007, 65521] for version in [1, 2]}
(OUT/'fixtures.json').write_text(json.dumps(fixtures, separators=(',', ':'))+'\n')
s0 = reference('reducer', 1007, 4096)
s1 = reference('reducer', 65521, 4096, 2, s0['state'])
(OUT/'reload-fixture.json').write_text(json.dumps(s1, indent=2)+'\n')
print('generated payloads and independent reference fixtures')

BAD = OUT/'adversarial'
BAD.mkdir(exist_ok=True)
for kind in KINDS:
    (BAD/f'{kind}-v99.fbc').write_bytes(bytecode(kind, 1)[:-1])
(BAD/'v99.js').write_text('function broken( {')
