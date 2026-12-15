"""The whole budget report in K: harvest, adapter, comparison, K vectors and faults."""
from pathlib import Path
import json
import struct
from budget import encode


def helper(*names):
    return ''.join(Path('oracle','report_'+name+'.rs').read_text()+'\n' for name in names)


def rename(code):
    assert code.count('    pub(crate) fn budget_report_for(')==1
    return code.replace('    pub(crate) fn budget_report_for(', '    pub(crate) fn lo_stock_report_for(')


def instrument(dest):
    p=dest/'loop/src/units/budget.rs'
    p.write_text(rename(p.read_text())+'\n'+helper('data','sample','log'))


# Units::budget_report_for converts the catalog and returns K's report.
def adapter(dest):
    p=dest/'loop/src/units/budget.rs'
    code=p.read_text()
    a=code.index('    pub(crate) fn budget_report_for(')
    b=code.index('\n    }\n',a)+6
    port='''    pub(crate) fn budget_report_for(
        &self,
        rows: Option<&mut Vec<PricedPath>>,
    ) -> (BudgetDistribution, Vec<String>) {
        lo_report_port(self, rows)
    }
'''
    p.write_text(code[:a]+port+code[b:]+'\n'+helper('data','adapter','contract'))


def generator(dest):
    p=dest/'loop/src/units/budget.rs'
    p.write_text(p.read_text()+'\n'+helper('data','sample','adapter','compare','bench'))


def load(paths):
    return sorted({line for p in paths for line in Path(p).read_text().split('\n') if line})


# Native K tests: each case lends exact loans and compares the result header,
# leader prices and the bytes of leader names, errors and priced rows.
def vectors(paths):
    lines=load(paths)
    sizes=dict(w=1,t=1,i=1,a=1,g=1,b=1,c=1,d=1,e=1,f=1,r=1,p=1,s=1,x=1,y=1)
    calls=[]
    def pack(seq):
        return encode(struct.pack('<'+'Q'*len(seq),*seq))
    for line in lines:
        words,text,inputs,margin,wanted,(wide,median,count,work),largest,errors,rows=json.loads(line)
        raw=text.encode()
        n,p,c=words[0],words[1],words[2]
        keys=p+sum(words[5+28*i+14]&0xffffffff for i in range(n))
        header=[wide,median,count,len(largest),len(errors),0,*work]
        flat=b''.join(name.encode() for name,_ in largest)+b''.join(e.encode() for e in errors)
        priced=[]
        for name,total,active in rows:
            flat+=name.encode()
            priced+=[total,len(active),*active]
        header[5]=sum(3+len(r[2]) for r in rows)
        prices=[ms for _,ms in largest]
        sizes['w']=max(sizes['w'],len(words)); sizes['t']=max(sizes['t'],len(raw)); sizes['i']=max(sizes['i'],len(inputs))
        sizes['a']=max(sizes['a'],5*n); sizes['g']=max(sizes['g'],n)
        sizes['b']=max(sizes['b'],4*n,2*(keys+n+4)); sizes['c']=max(sizes['c'],3+8*n,3+8*keys+8,2+4*n+2*c+2*(keys+n+8))
        # Owner ranges: at most one per index name for each selected package of each row.
        owners=n*(p+1)*(keys+4)
        sizes['d']=max(sizes['d'],6+2*(keys+4+keys+owners))
        sizes['e']=max(sizes['e'],1+8*n); sizes['f']=max(sizes['f'],5*c,owners)
        sizes['r']=max(sizes['r'],11+10+len(errors)); sizes['p']=max(sizes['p'],header[5])
        sizes['s']=max(sizes['s'],sum(len(e.encode()) for e in errors)); sizes['x']=max(sizes['x'],len(flat)); sizes['y']=max(sizes['y'],len(header)+len(prices)+len(priced))
        expect=header+prices+priced
        calls.append(f'lo_report_case(words: {pack(words)}, text: {encode(raw)}, inputs: {encode(bytes(inputs))}, margin: {margin}, wanted: {str(wanted).lower()}, expect: {pack(expect)}, flat: {encode(flat)})')
    z=sizes
    head=f"""fn lo_report_case(words, text, inputs: Slice[u8], margin: u64, wanted: bool, expect, flat: Slice[u8]) -> u32:
	facets fuel
	var w: FixedArray[u64, {z['w']}]=fixed_new()
	var a: FixedArray[u64, {z['a']}]=fixed_new()
	var g: FixedArray[u8, {z['g']}]=fixed_new()
	var b: FixedArray[u64, {z['b']}]=fixed_new()
	var c: FixedArray[u64, {z['c']}]=fixed_new()
	var d: FixedArray[u64, {z['d']}]=fixed_new()
	var e: FixedArray[u64, {z['e']}]=fixed_new()
	var f: FixedArray[u64, {z['f']}]=fixed_new()
	var r: FixedArray[u64, {z['r']}]=fixed_new()
	var p: FixedArray[u64, {z['p']}]=fixed_new()
	var s: FixedArray[u8, {z['s']}]=fixed_new()
	let n=words.len/8
	for i in 0..<n:
		w[i]=words.read_u64_le(i*8)
	let status=lo_units_report(w: w.as_slice().take(n), text:, inputs:, margin:, rows_wanted: wanted, checked: true, edit a: a.as_mut_slice(), edit g: g.as_mut_slice(), edit b: b.as_mut_slice(), edit c: c.as_mut_slice(), edit d: d.as_mut_slice(), edit e: e.as_mut_slice(), edit f: f.as_mut_slice(), edit result: r.as_mut_slice(), edit priced: p.as_mut_slice(), edit dst: s.as_mut_slice())
	if status!=0: return 1
	return lo_report_match(text:, expect:, flat:, r: r.as_slice(), p: p.as_slice(), s: s.as_slice())

fn lo_report_bytes(text: Slice[u8], word: u64, flat: Slice[u8], at: u32) -> bool:
	let start=as_u32(word>>32)
	let count=as_u32(word&0xffffffff)
	if start>text.len or count>text.len-start or at>flat.len or count>flat.len-at: return false
	return flat.eq_at(at, text.tail(start).take(count))

fn lo_report_match(text: Slice[u8], expect, flat: Slice[u8], r, p: Slice[u64], s: Slice[u8]) -> u32:
	facets fuel
	if expect.len<88: return 2
	for i in 0..<11:
		if r[i]!=expect.read_u64_le(i*8): return 3+i
	let leaders=as_u32(r[3])
	let errors=as_u32(r[4])
	var at: u32=0
	for j in 0..<leaders:
		if r[12+2*j]!=expect.read_u64_le((11+j)*8): return 20
		if not lo_report_bytes(text:, word: r[11+2*j], flat:, at:): return 21
		at+=as_u32(r[11+2*j]&0xffffffff)
	for j in 0..<errors:
		let word=r[11+2*leaders+j]
		if not lo_report_bytes(text: s, word:, flat:, at:): return 22
		at+=as_u32(word&0xffffffff)
	var k: u32=0
	var x: u32=11+leaders
	while k<as_u32(r[5]):
		if not lo_report_bytes(text:, word: p[k], flat:, at:): return 23
		at+=as_u32(p[k]&0xffffffff)
		let active=as_u32(p[k+2])
		for i in 0..<active+2:
			if p[k+1+i]!=expect.read_u64_le((x+i)*8): return 24
		x+=active+2
		k+=active+3
	if at!=flat.len or x*8!=expect.len: return 25
	return 0
"""
    tests=[]
    assert lines
    for i in range(0,len(calls),8):
        tests.extend([f'pub fn test_lo_report_{i}() -> u32:','\tfacets fuel'])
        for j,call in enumerate(calls[i:i+8],1):
            tests.append(f'\tif {call}!=0: return {j}')
        tests.append('\treturn 0')
    return len(lines),head+'\n'.join(tests)+'\n'


# Each named fault changes one decision of report.lsrk; the Wasm replay refuses it.
FAULTS = {
    'path_words': ('c[3*i+1]=as_u64(2*start)<<32|as_u64(2*(k-start))', 'c[3*i+1]=as_u64(start)<<32|as_u64(k-start)'),
    'named_at': ('\t\tlet at=as_u64(names.len)\n\t\tif not lo_units_put(text:, name: whole.at(2*key)', '\t\tlet at=as_u64(names.len)+1\n\t\tif not lo_units_put(text:, name: whole.at(2*key)'),
    'no_closure': ('if (u.flags&32)!=0:', 'if (u.flags&32)==64:'),
    'closure_twice': ('if done.at(root)==0:', 'if done.at(root)<2:'),
    'owner_order': ('if seen.at(p)!=0: o=', 'if seen.at(p)==0: o='),
    'margin_keys': ('b[m]=lo_catalog_word(units.at(i).check)', 'b[m]=lo_catalog_word(units.at(i).id)'),
    'no_every': ('if size!=0:\n\t\t\tif not errs.push(used<<32|size): return false\n\t\t\tinfo[1]=used+size\n\treturn true', 'if size==1:\n\t\t\tif not errs.push(used<<32|size): return false\n\t\t\tinfo[1]=used+size\n\treturn true'),
    'unsorted': ('if not errs.push(perrs.at(2*as_u32(j)+1)): return false', 'if not errs.push(perrs.at(2*i+1)): return false'),
    'copy_margin': ('copied: true, sum:', 'copied: false, sum:'),
    'budget_flag': ('a[5*i+4]=u.budget_ms\n\t\t\tflag=flag|4', 'a[5*i+4]=u.budget_ms\n\t\t\tflag=flag|0'),
    'measured_flag': ('a[5*i+2]=1', 'a[5*i+2]=0'),
    'inputs': ('if inputs[p]!=0: flag=6', 'if inputs[p]==0: flag=6'),
    'replace': ('entries[base+1]=start', 'entries[base+1]=end'),
    'work_steps': ('lo_units_add_work(edit work:, slot: 0, amount: as_u64(cases.len/2))', 'lo_units_add_work(edit work:, slot: 0, amount: 0)'),
    'leader_price': ('result[12+2*j]=cases.at(2*as_u32(index)+1)', 'result[12+2*j]=cases.at(2*as_u32(index))'),
    'wide_order': ('info[0]=c[0]', 'info[0]=c[1]'),
}


def faults(run, laser, stage, vectors):
    source=(stage/'units.lsrk').read_text()
    refused=[]
    for label,(before,after) in FAULTS.items():
        assert source.count(before)==1, label
        (stage/'fault.lsrk').write_text(source.replace(before,after))
        run([laser,'build','fault.lsrk','--dev','--lean','--target=wasm32','-o','fault.wasm'],cwd=stage)
        out=run(['node','oracle/report.js',stage/'fault.wasm',*vectors],reject=True)
        assert 'AssertionError' in out or 'Error' in out,(label,out[-300:])
        refused.append(label)
    return dict(command='laser build fault.lsrk --dev --lean --target=wasm32 -o fault.wasm && node oracle/report.js fault.wasm oracle/report.jsonl',refused=refused)
