import os, pathlib, subprocess
d = pathlib.Path(os.environ["LANE_ROOT"]) / "scratch"
src = (d/"tests.lsrk").read_text()
for old, new in [
    ("days+%719468", "days+%719467"),
    ("s: b\"February\"", "s: b\"Feb\""),
    ("s: b\"Thursday\"", "s: b\"Thu\""),
    ("c==69 or c==101", "c==101"),
    ("if first==45: sign=f.sign", "if first==45: sign=0"),
    ("if scale<0: return f64_to_bits(x/p)", "if scale<0: return f64_to_bits(x*p)"),
    ("let exponent=e+as_i64(top)+1", "let exponent=e+as_i64(top)+2"),
    ("scale: k-800, tail: true", "scale: k-800, tail: false"),
    ("if ratio>0.0", "if ratio>=0.0"),
    ("(v.bits&f.inf)==f.inf", "(v.bits&f.inf)!=f.inf"),
    ("let scaled=f32_to_f64(percent)*100.0", "let scaled=f32_to_f64(percent)*10.0"),
    ('text: b"invalid float literal"', 'text: b"invalid literal"'),
    ("if align==1: left=extra", "if align==1: left=0"),
    ("increment=cmp>=0", "increment=cmp>0"),
    ("if guard and (sticky or (a[0]&1)!=0)", "if guard"),
    ("var scientific=mode==2", "var scientific=false"),
    ("value<0.0001", "value<0.000001"),
    ("single: mode==1 or mode==6", "single: mode==6"),
    ('s: b"Fixed("', 's: b"Wrong("'),
    ("needed: pos, status: 1", "needed: 0, status: 1"),
    ("if js and place>=15", "if js and place>=17"),
    ("point<=-6 or point>21", "point<=-6 or point>20"),
    ("if js and mag==0", "if js and mag==1"),
    ("pos: as_u64(at), bits:, mode: 5", "pos: 0, bits:, mode: 5"),
    ("v: 0-%value", "v: value"),
    ("48+rest%10", "49+rest%10"),
    ('s: b"true"', 's: b"True"'),
    ("if tag==6 and value<=4294967295", "if tag==7 and value<=4294967295"),
    ("if tag==5: return num_float", "if tag==7: return num_float"),
    ("let start=as_u32(value>>32)", "let start=as_u32(value>>33)"),
    ("c: 240|(c>>18)", "c: 241|(c>>18)"),
    ("if c==244: hi=143", "if c==244: hi=144"),
    ("c<55296 or c>=57344", "c<55297 or c>=57344"),
    ("if c==after: skip=true", "if c==after: skip=false"),
    ("next=next+2", "next=next+0"),
    ("end: at, left: cap-at, needed: pos", "end: 0, left: cap-at, needed: pos"),
]:
    assert src.count(old) == 1 and old != new, old
    path = d/"bad.lsrk"
    path.write_text(src.replace(old, new))
    p = subprocess.run([os.environ["LASER"], "test", path, "--target=native64"], capture_output=True, text=True)
    log = p.stdout + p.stderr
    assert p.returncode and "FAIL test_num_" in log, log
    print(old, "->", new, next(line for line in log.splitlines() if "FAIL" in line))
