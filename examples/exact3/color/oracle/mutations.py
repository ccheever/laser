"""Only a wrong result in an executed K test counts as a rejection."""
import os
import subprocess
from pathlib import Path
import re
import json

scratch = Path(os.environ['LANE_ROOT']) / 'scratch'
code = (scratch / 'replay.lsrk').read_text()
seeds = [
    ('equal hue', 'd<=0.0', 'd<0.0'),
    ('converted arc', 'if not written:', 'if written:'),
    ('keyword', '0x01ff0000', '0x01ff0001'),
    ('hex expansion', 'if n<6: rgba=', 'if n<4: rgba='),
    ('current', 'return color_empty(3)', 'return color_empty(0)'),
    ('CSS space', 'or b==13 or b==12', 'or b==13 or b==11'),
    ('number scan', 'state==4 or state==7', 'state==4 or state==6'),
    ('decimal', 'num_parse_f64(word)', 'num_parse_f32(word)'),
    ('angular unit', 'return v*360.0', 'return v*180.0'),
    ('missing', 'if q==COLOR_MISSING: missing=missing|8', 'if q==COLOR_MISSING: missing=missing|4'),
    ('legacy HWB', 'let g=w/(w+b)', 'let g=b/(w+b)'),
    ('profile case', 'if fold: name[i]', 'if not fold: name[i]'),
    ('profile table', 'kCGColorSpaceDCIP3', 'kCGColorSpaceDCIP4'),
    ('UTF-8', 'if c==237: hi=159','if c==237: hi=191'),
    ('repair', 'color_issue(kind: 3,count:', 'color_issue(kind: 4,count:'),
    ('messages', 'no space between', 'some space between'),
    ('capacity', 'scratch.len<8', 'scratch.len<200'),
    ('spelling', 'b"xyz-d65",edit output:', 'b"xyz-d60",edit output:'),
    ('JS digits', 'let nx=color_js(v: v.x', 'let nx=color_js(v: v.y'),
    ('matrix', '0.4865709486482162', '0.3865709486482162'),
    ('gamut', 't.x<=1.0001', 't.x<=0.01'),
    ('sRGB decode', 'a/12.92', 'a/12.00'),
    ('sRGB encode', '1.055*v-0.055', '1.055*v-0.050'),
    ('pixel alpha', 'f64_round(alpha*255.0)', 'f64_round(alpha*253.0)'),
    ('P3 to sRGB', 'return color_linear_p3_to_srgb(t:)', 'return t'),
    ('sRGB to P3', '0.8224619687143622', '0.6224619687143622'),
    ('PQ', '10000.0*v.x/203.0', '10000.0*v.x/200.0'),
    ('HLG', 'scene=a*0.264962559786400154', 'scene=a*0.25'),
    ('Oklab', '0.4122214708', '0.4122214707'),
    ('power', 'let t1=color_high(((zh+zl)+dh)+integer)', 'let t1=color_high(((zh+zl)+dh)+integer+0.1)'),
    ('cube root', 'if color_fits_cube(q: (root<<1)|1', 'if color_fits_cube(q: (root<<1)|0'),
    ('sine', 'let s1= -0.16666666666666632', 'let s1= -0.16'),
    ('polar angle', 'return color_signed_value(v: angle,sign: color_sign_of(y))', 'return angle'),
    ('mix space', 'if w.space!=space:', 'if w.space==space:'),
    ('premultiplication', 'let p=x*aa', 'let p=x'),
    ('analogous channels', 'kinds=kinds|color_kind', 'kinds=kinds&color_kind'),
    ('both missing', 'if (prior&bit)==0: return other\n\treturn 0.0', 'if (prior&bit)==0: return other\n\treturn 1.0'),
    ('one missing', 'if (prior&bit)==0: return other', 'if (prior&bit)==0: return v'),
    ('hue parser', 'return number|1024|32', 'return number|1024|64'),
    ('method text', 'b" longer hue"', 'b" shorter hue"'),
    ('default', 'space: COLOR_OKLAB,hue: COLOR_SHORTER', 'space: COLOR_LAB,hue: COLOR_SHORTER'),
]
results = {}
for name, before, after in seeds:
    if before not in code:
        print("Missing mutation",name,flush=True)
        continue
    path = scratch / 'seed.lsrk'
    path.write_text(code.replace(before, after, 1))
    p = subprocess.run([os.environ['LASER'], 'test', path, '--target=native64'],
                       capture_output=True, text=True)
    log = p.stdout+p.stderr
    failure = re.search(r'FAIL (test_color_\w+): pilot=Ok\(0\).* 0 0.* 0 0',log)
    if p.returncode and failure:
        results[name] = failure.group(1)
        print('Rejected',name,failure.group(1),flush=True)
    else:
        print('Unconfirmed',name,log[:400],flush=True)
assert len(results) == len(seeds)
(scratch/'mutations.json').write_text(json.dumps(results,indent=2))
