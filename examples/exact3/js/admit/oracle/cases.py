"""Read literal test inputs from the pin, keeping source bytes intact."""
import ast
import os
import random
import re
from pathlib import Path

root = Path(os.environ['RUST_TREE'])
tmp = Path(os.environ['TMPDIR'])
matrix = (root / 'js/admit/tests/matrix.rs').read_text()
literal = r'"(?:[^"\\]|\\.)*"'

def decode(s):
    return ast.literal_eval(re.sub(r'\\u\{([0-9a-fA-F]+)\}', lambda m: chr(int(m[1],16)),s))

def pairs(part):
    return [(decode(x),decode(y) if y.startswith('"') else aliases[y])
            for x,y in re.findall(r'\(\s*('+literal+r'),\s*('+literal+r'|\w+),?\s*\)',part)]

aliases = {key:decode(value) for key,value in re.findall(r'let (\w+) = ('+literal+r');',matrix)}
good = matrix.split('r#"')[1].split('"#;')[0]
lhs = list(map(decode,re.findall(literal,matrix.split('for lhs_fn in [')[1].split('] {')[0])))
bad = pairs(matrix.split('let cases:')[1].split('];\n    for')[0])
app = pairs(matrix.split('let cases = [')[1].split('];\n    for')[0])
deep = 'export const x = obj['+'('*20000+'"constructor"'+')'*20000+'];'
fixtures = [good,aliases['top_level'],aliases['in_fn'],aliases['shorthand_fn'],*lhs,
            *(s for _,s in bad+app),deep]
print('matrix',len(fixtures),len(lhs),len(bad),len(app))
edge = ['', '/*','//','"','\'','`','`${','/\n','/\\','0x','0b2','.1_','1._','1.0n','1e','1e+_',
        '01','1_','2π','0x_1','1e1n','1.2E-3','0x1_0n','1..a','a?.1','💡','a\u200c','𝔸','²',
        'a\\u....','\\u0023','\\u{3C0}','"\\uD834\\uDD1E"','"\\xFF" in globalThis','"\\',
        '"\\u000"','"\\x0"','"\\1"','"\\09"','"\\0"','"a\\\r\nb"','`\r\n\u2029`','\x00window',
        'function f(){return {window,Math, crypto};}', 'function f(){return Math["a\\\"\\\\b"]}',
        'Date.parse;Date.UTC;Date.now;crypto.randomUUID;crypto.getRandomValues;setTimeout',
        'typeof x.y; "foo" in globalThis; typeof Math.require','require("x"); import "node:x"']
for depth in [30,31,32,33,64,128]:
    for a,b in [('require(',')'),('obj[',']')]:
        edge.append(a+'('*depth+'"eval"'+')'*depth+b)
for op in '= += -= *= /= %= &= |= ^= **= <<= >>= &&= ||= ??= >>>= ++ -- == =>'.split():
    edge.append('function f(){ window '+op+' 1; }')
assert (len(fixtures),len(lhs),len(bad),len(app)) == (106,9,81,11)
analysis = (root/'js/admit/src/analysis.rs').read_text()
foreign, non_det, math, builtin = [
    re.findall(r'"([^"]+)"', body.split('\n}')[0])
    for body in analysis.split('pub(crate) fn ')[1:5]]
for word in foreign + non_det:
    edge.extend([word, 'function f(){return {' + word + '};}'])
for word in math + ['constructor','random','toString','']:
    edge.extend(['Math.'+word, 'Math?.["'+word+'"]', 'Math["'+word+'"] = 3'])
for word in builtin + ['node:test','fs/','nonbuiltin']:
    edge.extend(['require("'+word+'")', 'import "'+word+'"'])
edge.extend(['function f(){return {\\u0077indow,Date,crypto,Math,setTimeout};}',
             'for await (const item of [a]) {}', 'for (x.y of [a]) {}',
             'async function f(){function g(){return await [x]}}',
             'async function f(){{ return await [x] }}',
             'function f(){for ({a:{window}} of xs) {}}',
             'typeof window.other(); typeof top.document; typeof globalThis',
             'import.meta; #import.meta; x.import.meta; x?.import.meta',
             'function f(){Date.UTC=1; Date.now++; crypto.randomUUID++; ++setTimeout}',
             'x[-i]; x[+j]; x[~k]; x[i&1]; x[0]; x[i>>>1]; x[1|0]',
             'let x=1; x\n++/a/; /\\//g;', 'class C {constructor(){}}',
             'require(\u0060n\u0024{"od"}e:foo\u0060)', '"\\uD83D\\uDE00" in globalThis',
             '"\\t\\r\\n\\v\\f\\b\\0" in globalThis','"\\u{1F600}" in globalThis',
             'const x=0B10_10n+0o7_7+0XFF_FF+1.e-4;', '/*\r\n\u2028*/ window',
             'import("path"); function f(){ window; eval; Date; }'])
rng = random.Random(4179)
parts = ['window','Math','Date','typeof','of','await','async','class','constructor','require','eval',
         'for','let','return','function','=>','crypto','now','globalThis','x','getRandomValues','with',
         '0','/a/','0x1','π','\r','\n','//','/* */','?.','++','--','"eval"',"'node:x'",'`a${x}`',
         '(',')','[',']','{','}',':',',',';','+','-','/','.','=', '?',"'x'",'import','meta','from']
audit = [r'"\u{0000041}" in globalThis', r'"\u{000041}" in globalThis',
         r'"\u{41', r'\u{41', r'\u{0000077}indow', r'\u{000077}indow',
         'a\u200c', 'a\u200d', 'a\u200e', r'a\u200D', r'a\u200C', r'a\u200E',
         'typeof\x0bwindow', 'typeof\x0cwindow', 'for (;x of [k];) {}',
         'for (x of [k]) {}', 'for (let i=0;x of [k];) {}',
         'const x=class {}[k]', 'const x=(class { constructor() {} })',
         r'"\u{10ffff}" in globalThis', r'"\u{110000}" in globalThis']
# Round 2: escaped starts, multiline errors, exact surrogate tails,
# dotted headers, and nested braces inside a template substitution.
audit.extend([r'\u0031', r'a\u0031', r'\u200C', r'\u0061',
              '\x60\n'+r'\u{0000041}'+'\x60', '\x60\r\n'+r'\u{000041}'+'\x60',
              r'a\ud835\udd38', r'a\ud835\udd38b', r'a\ud835\udd3',
              r'"\ud83d\ude00', r'"\ud83d\ude00"',
              'x.for (a of [k])', 'x?.for (a of [k])', 'for (a of [k])',
              'x.for await (a of [k])', 'for await (a of [k])',
              'x = \x60$\x7bf({a: 1}, window)}\x60', '\x60$\x7b{a:{b:1}}.a + Date}\x60',
              '\x60$\x7b{}}\x60', '0o7', '0o8','0a','0A','0_','0n','9n','.0','.0n'])
# Neighbors of surviving guards, including keys and binding contexts.
audit.extend(['Math("random")','Math?.("random")','Math.["random"]',
              'x.return[k]', 'x.yield[k]', 'function f(){window >>> 2}',
              'function f(){window >> 2}', 'function f(){[window,[x]+y]=xs}',
              'function f(){[window,f([x]+y)]=xs}', 'function f(){[window,{x}+y]=xs}',
              'x;function f(){}[k]', 'x;async function f(){}[k]',
              'x = async function f(){}[k]', 'class X {}[k]', 'a of [k]',
              'x(a of [k])','await(a of [k])', 'for (a of [k]) {}',
              'class X { m(){ return !constructor() }}','x["ok"]',
              'class C extends [k] {}', 'abcdefghijkl', 'do /foo/;',
              'a\n++/x/;','x()++/x/', 'x[0]++/x/','x.return++/x/',
              'x=1; /x/;','x=1\n++ /window/;','a++ ++ /window/;',
              r'\u0041',r'\u005A',r'\u0061',r'\u007A',r'\u00AA',
              r'"\uD800\uDFFF"', r'"\uD800\uDC00"', r'"\uDFFF"',r'"\uD800"',
              r'"\u0061\uDC00"',r'"\uD800\xDC00"',r'"\uD800xudc00"',
              r'"\uD7FF\uDFFF"',r'"\uE000\uDFFF"', r'"\uDBFF\uDFFF"'])
for n in range(1,21):
    audit.extend(['require("'+'z'*n+'")','z'*n])
audit.extend(['/x/a','/x/z','/x/A','/x/Z','/x/awindow','/x/zwindow',
              '.of /window/', '.return /window/', '?.yield /window/',
              '"\U00010000"', '"\u0800"', 'constructor + constructor()'])
seeded=[' '.join(rng.choices(parts,k=rng.randrange(1,40))) for _ in range(1500)]
(tmp/'fixture-count').write_text(str(len(fixtures)))
for filename, group in [('cases',fixtures+edge+seeded+audit), ('boundaries',edge),
                        ('random',seeded[:64]), ('audit',audit)]:
    (tmp/filename).write_bytes(b'\xff'.join(s.encode() for s in group))

def quote(s):
    return 'b"'+''.join(chr(x) if 32<=x<127 and x not in (34,92) else f'\\x{x:02x}' for x in s.encode())+'"'

with (tmp/'matrix.lsrk').open('w') as f:
    def emit(line):
        print(line,file=f)
    emit('// Matrix fixtures from the pinned tests/matrix.rs. See oracle/cases.py.')
    def test(name,inputs):
        emit(f'\npub fn test_ja_{name}() -> bool:')
        emit('  facets no_gc, fuel')
        for label,s,origins,mode in inputs:
            emit(f'  // {label}')
            for o in origins:
                emit(f'  if not ja_matrix(s:{quote(s)},origin:{o},mode:{mode}): return false')
        emit('  return true')
    test('guarded',[('all grants',good,[0,1],0)])
    test('lazy',[('top level',aliases['top_level'],[0,1],1),
                 ('app',aliases['in_fn'],[0],2),
                 ('dependency',aliases['in_fn'],[1],3),
                 ('shorthand',aliases['shorthand_fn'],[1],4)]
         + [('assignment target',s,[1],5) for s in lhs])
    for i in range(0,len(bad),10):
        test(f'residual_{i}',[(label,s,[0,1],6) for label,s in bad[i:i+10]])
    test('capabilities',[(label,s,[0],7) for label,s in app])
    emit('''
pub fn test_ja_deep() -> bool:
  facets no_gc, fuel
  var t: FixedArray[u32, 721000]=fixed_new()
  var buf: FixedArray[u8, 40100]=fixed_new()
  var dst: FixedArray[u8, 200]=fixed_new()''')
    emit('  let s='+quote(deep))
    emit('  let n=ja_admit_source(s:,origin:1,grants:0,edit t:t.as_mut_slice(),edit buf:buf.as_mut_slice(),edit dst:dst.as_mut_slice())')
    emit('  return n>=28 and dst.read_u32_le(16)==0')
