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
]:
    assert src.count(old) == 1, old
    path = d/"bad.lsrk"
    path.write_text(src.replace(old, new))
    p = subprocess.run([os.environ["LASER"], "test", path, "--target=native64"], capture_output=True, text=True)
    log = p.stdout + p.stderr
    assert p.returncode and "FAIL test_num_" in log, log
    print(old, "->", new, next(line for line in log.splitlines() if "FAIL" in line))
