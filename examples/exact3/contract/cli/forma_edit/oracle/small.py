from stage import *
def body(module,name):
    s=(rust/'contract/cli/src'/('forma_'+module+'.rs')).read_text()
    i=s.index('fn '+name+'(')
    return s[s.rindex('\n',0,i)+1:s.index('\n}',i)+2]+'\n'
def make():
    source=''.join(body(mod,n) for mod,names in [('contract','string_literal depth lines joined inverse restore file_diff'),('history','scan border overlap'),('param_lines','word'),('rows','value_range')] for n in names.split())
    (work/'bodies.rs').write_text('mod forma_contract {pub(crate) use super::depth;}\n'+source)
    shutil.copy(here/'small.rs',work)
def tests(data,lit):
    s=''
    for i,row in enumerate(data.splitlines()):
        mode,a,*rest=row.split('\t')
        s+=f'pub fn test_cli_fe_small_{i}() -> bool:\n\tvar pair: FixedArray[u32, 2]=fixed_new()\n'
        if mode=='R':
            key,x,y,same,code,start,end=rest
            s+=f'''	if cli_value_range(s: {lit(a)}, key: {key}, start: {x}, end: {y}, same: {same}, state: false, edit result: pair.as_mut_slice())!={code}: return false
	return pair[0]=={start} and pair[1]=={end}
'''
        else:
            b,d,cut,depth,word,overlap,line,remove,count,put,nl,expected,diff=rest
            s+=f'''	if cli_history_scan(s: {lit(a)}, edit pair: pair.as_mut_slice())!=2: return false
	if pair[0]!={d} or pair[1]!={cut}: return false
	if cli_depth({lit(a)})!={depth} or cli_param_word({lit(a)})!={word}: return false
	if cli_history_overlap(a: {lit(a)}, b: {lit(b)})!={overlap}: return false
	var m: FixedArray[u32, 6]=fixed_new()
	if cli_inverse(a: {lit(a)}, b: {lit(b)}, edit meta: m.as_mut_slice())!=6: return false
	if m[0]!={line} or m[1]!={remove} or m[2]!={count} or m[5]!={nl}: return false
	let before={lit(a)}
	if m[3]>m[4] or m[4]>before.len or m[4]-m[3]!={len(put)//2}: return false
	if not before.eq_at(m[3], {lit(put)}): return false
	var dst: FixedArray[u8, 128]=fixed_new()
	if cli_restore(s: {lit(b)}, put: {lit(put)}, line: {line}, remove: {remove}, count: {count}, newline: {nl}, edit dst: dst.as_mut_slice())!={len(expected)//2}: return false
	if not dst.as_slice().eq_at(0, {lit(expected)}): return false
	var diffbuf: FixedArray[u8, 256]=fixed_new()
	if cli_file_diff(path: b"x", a: {lit(a)}, b: {lit(b)}, edit dst: diffbuf.as_mut_slice())!={len(diff)//2}: return false
	return diffbuf.as_slice().eq_at(0, {lit(diff)})
'''
    return s
