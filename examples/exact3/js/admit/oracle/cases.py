"""Read literal test inputs from the pin, keeping source bytes intact."""
import ast
import os
import random
import re
from pathlib import Path

root = Path(os.environ['LANE_ROOT'])
tmp = root / 'scratch'
matrix = (root / 'rust/js/admit/tests/matrix.rs').read_text()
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
rng = random.Random(4179)
parts = ['window','Math','Date','typeof','of','await','async','class','constructor','require','eval',
         'for','let','return','function','=>','crypto','now','globalThis','x','getRandomValues','with',
         '0','/a/','0x1','π','\r','\n','//','/* */','?.','++','--','"eval"',"'node:x'",'`a${x}`',
         '(',')','[',']','{','}',':',',',';','+','-','/','.','=', '?',"'x'",'import','meta','from']
cases=fixtures+edge+[' '.join(rng.choices(parts,k=rng.randrange(1,40))) for _ in range(1500)]
(tmp/'cases').write_bytes(b'\xff'.join(s.encode() for s in cases))
