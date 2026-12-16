"""Only a wrong result in an executed K test counts as a rejection."""
import os
import subprocess
from pathlib import Path
import parity
import json
import guards

scratch = Path(os.environ["COLOR_BUILD"])
code = (scratch / 'replay.lsrk').read_text()
seeds = [
    ('tag refusal', 'requires space<=17\n\treturn color_result(color_run(t: v,space:,encode: false))',
     'requires space<=18\n\treturn color_result(color_run(t: v,space:,encode: false))'),
    ('mix tags', 'if index==9: return COLOR_XYZ50\n\tif index==10: return COLOR_XYZ65',
     'if index==9: return COLOR_XYZ65\n\tif index==10: return COLOR_XYZ50'),
    ('NaN classification', 'if x!=x: return x+x\n\tvar a=color_magnitude(x)',
     'if x!=x: return 0.0\n\tvar a=color_magnitude(x)'),
    ('profile fourth', 'for slot in 0..<4:', 'for slot in 0..<3:'),
    ('transparent mix', 'if alpha>0.0: return v/alpha', 'if alpha>=0.0: return v/alpha'),
    ('powerless hue', 'e.y)<0.000001', 'e.y)<0.00001'),
    ('overflowing alpha', ' or color_magnitude(a)>=inf: return color_empty(0)', ': return color_empty(0)'),
    ('atan low word', '3.061616997868383e-17','3.061616997868383e-18'),
    ('five digit hex', 'n!=5 and n!=7', 'n!=5 and n!=6 and n!=7'),
    ('ProPhoto knee', 'if a<1.0/512.0:', 'if a<=1.0/512.0:'),
    ('matrix inverse', 'm.e*m.i-m.f*m.h', 'm.e*m.i+m.f*m.h'),
    ('zero tie', 'if a==b and COLOR_RIGHT_TIE:', 'if a==b and not COLOR_RIGHT_TIE:'),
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
    ('HLG', 'scene=a*color_hlg_white()', 'scene=a*0.25'),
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
    changed = code.replace(before, after, 1)
    if name == "tag refusal":
        original = guards.predicates(code)
        assert original in changed
        changed = changed.replace(original, guards.predicates(changed), 1)
    path.write_text(changed)
    p = subprocess.run([os.environ['LASER'], 'test', path, '--target=native64', '--json'],
                       capture_output=True, text=True)
    report = parity.inspect(path, p.stdout)
    witnesses = [f["test"] for f in report["failures"] if
                 f["path"] == str(path) and f["pilot"] == "Ok(0)" and
                 f["o3_success"] and f["checked_success"] and
                 all(f[arm] == f["test"]+" 0 0" for arm in ("native-o3","native-asan-ubsan"))]
    if p.returncode == 1 and not report["ok"] and witnesses:
        results[name] = witnesses[0]
        print("Rejected",name,witnesses[0],flush=True)
    else:
        print("Unconfirmed",name,p.stderr[:400],report["failures"][:1],flush=True)
assert len(results) == len(seeds)
(scratch/'mutations.json').write_text(json.dumps(results,indent=2))
