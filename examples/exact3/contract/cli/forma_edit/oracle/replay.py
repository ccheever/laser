from stage import here
import collect, small

def lit(h):
    return 'b"'+''.join('\\x'+h[i:i+2] for i in range(0,len(h),2))+'"'
def quotes(data):
    tests=''
    for i,line in enumerate(data.splitlines()):
        s,v=line.split('\t')
        size=len(v)//2
        tests+=f'''pub fn test_cli_fe_quote_{i}() -> bool:
	var dst: FixedArray[u8, {size}]=fixed_new()
	if cli_string_literal(s: {lit(s)}, edit dst: dst.as_mut_slice())!={size}: return false
	if not dst.as_slice().eq_at(0, {lit(v)}): return false
	for j in 0..<{size}:
		if cli_string_literal(s: {lit(s)}, edit dst: dst.as_mut_slice().take_mut(j))!=-1: return false
	return true
'''
    tests+='''pub fn test_cli_fe_encoding() -> bool:
	var dst: FixedArray[u8, 9]=fixed_new()
	return cli_string_literal(s: b"\\xff", edit dst: dst.as_mut_slice())==-2
'''
    return tests

def selected(parts):
    result=''
    for part in parts.split():
        if part=='plan':result+=(here/'plan_guards.lsrk').read_text()
        elif part=='quote':
            result+=quotes((here/'vectors.tsv').read_text())
        elif part=='small':
            result+=small.tests((here/'small.tsv').read_text(),lit)
        else:
            filename={'ops':'operations','row':'rows','param':'params','request':'requests'}.get(part,part)
            lines=(here/(filename+'.jsonl')).read_text().splitlines()
            if part=='split':
                result+=collect.param_tests(lines,lit).replace('test_cli_fe_param_', 'test_cli_fe_split_').replace('cli_line_of(', 'cli_split(')
            else:
                result+=getattr(collect,('op' if part=='ops' else 'comment' if part=='comments' else part)+'_tests')(lines,lit)
    return result

def seam_tests():
    return ''.join(p.read_text() for p in sorted(here.glob('*_tests.lsrk')))
