import shutil

def compare(run,oracle,w):
    rust=(run.tree/'cli/src/static_web.rs').read_text()
    (w/'web_stock.rs').write_text('use std::path::PathBuf;\n'+rust[rust.index('pub(super) struct Options'):rust.index('#[cfg(test)]')])
    shutil.copy(oracle/'adapter/web.rs',w)
    shutil.copy(oracle/'web_cases.rs',w)
    run.run('rustc','--edition=2021','-O','web_cases.rs','-L','.','-lstatic=manual','-o','web_cases')
    return int(run.run(w/'web_cases'))

def replay(oracle):
    from replay import lit
    import struct
    data=(oracle/'web.bin').read_bytes()
    cursor=0
    def field():
        nonlocal cursor
        n,=struct.unpack_from('<I',data,cursor)
        cursor+=4+n
        return data[cursor-n:cursor]
    out=['''fn xl_parse(line,want: Slice[u8],json,closure: u32) -> bool:
	facets fuel
	var s: FixedArray[u32,15]=fixed_new()
	var dst: FixedArray[u8,512]=fixed_new()
	let size=xcli_web_options(line:,utf8: true,edit s: s.as_mut_slice(),edit dst: dst.as_mut_slice())
	if s[13]!=json or s[14]!=closure: return false
	if want[0]==0: return size==as_i64(want.len-1) and s[0]==0 and dst.as_slice().eq_at(0,want.tail(1))
	if size!=0 or s[0]!=1: return false
	if (s[7]!=0)!=(want[1]!=0) or (s[10]!=0)!=(want[2]!=0): return false
	if (s[11]!=0)!=(want[3]!=0): return false
	if s[11]!=0 and s[12]+1!=as_u32(want[3]): return false
	var p: u32=4
	for j in 1..<7:
		if j==5: continue
		let i=s[j]
		if (i!=0)!=(want[p]!=0): return false
		p+=1
		if i!=0:
			let n=want.read_u32_le(p)
			p+=4
			if not xcli_p_word_eq(line:,i:,word: want.tail(p).take(n)): return false
			p+=n
	return p==want.len
''']
    while cursor<len(data):
        line,want=field(),field()
        n,=struct.unpack_from('<I',line)
        starts=struct.unpack_from('<'+'I'*n,line,4)+(len(line)+1,)
        words=[line[a:b-1] for a,b in zip(starts,starts[1:])]
        out.append(f'''pub fn test_xcli_web_{len(out)-1}() -> bool:
	facets fuel
	return xl_parse(line: {lit(line)},want: {lit(want)},json: {int(b'--json' in words)},closure: {int(b'--closure' in words)})
''')
    assert len(out)==42
    return '\n'.join(out)

def mutations(run,body,tests):
    from batch import refuse
    seeds=[('app','xl_value(line:,i: 2)','xl_value(line:,i: 1)',2),
           ('json','s[13]=1','s[13]=0',3),('closure','s[14]=1','s[14]=0',3),
           ('out','if s[2]==0:','if s[2]!=0:',4),
           ('agent','b"--agent-manifest"','b"--bad-agent-manifest"',7),
           ('fragment','b"--fragment"','b"--Fragment"',8),
           ('default history','if embed: s[12]=1','if embed: s[12]=0',9),
           ('hash','s[12]=2','s[12]=1',10),('memory','b"memory"','b"Memory"',11),
           ('element','--element requires','--element needs',19),
           ('debug','Unknown --history mode','unknown --history mode',16),
           ('duplicate','b" is repeated"','b" is duplicate"',33)]
    return refuse(run,body,tests,['web'],[(a,b,c,'web_'+str(i)) for a,b,c,i in seeds],6,'launch')
