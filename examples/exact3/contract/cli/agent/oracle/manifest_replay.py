from pathlib import Path


def literal(s):
    data = bytes.fromhex(s) if s!='-' else b''
    return 'b"'+''.join(chr(i) if 32<=i<127 and i not in (34,92) else '\\x%02x'%i for i in data)+'"'


unpack = Path('values_test.in').read_text().split('fn cli_test_value')[0].split('\n',1)[1]
head = Path('manifest_test.in').read_text()
cases=[]
for i,line in enumerate(Path('manifest.tsv').read_text().splitlines()):
    *inputs,ok,answer=line.split('\t')
    assert len(inputs)==7
    params=[key+': '+literal(value) for key,value in zip(('packed','text','app','r','q','m','columns'),inputs)]
    params.extend(['success: '+('true' if ok=='1' else 'false'),'answer: '+literal(answer)])
    cases.append(f'pub fn test_cli_plan_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn cli_manifest_case('+', '.join(params)+')\n')
for module in ('routes','tool_schema','schema','agent_manifest'):
    Path(module+'_test.lsrk').write_text('\n'.join([head,unpack,*cases]))

# Exercise the same reference plans through the publishing API. Force
# both a truncated output and an invalid cursor before every append.
body = head.replace('cli_prepare_face, cli_append_tool, cli_manifest_finish',
                    'cli_prepare_face, cli_manifest_finish\nfrom "commit.lsrk" import cli_commit_tool, cli_commit_checked')
body = body.replace('cli_append_tool(', 'cli_commit_tool(')
body = body.replace('for i in 0..<as_u32(nt):','let ntools=as_u32(nt)\n\tfor i in 0..<ntools:')
line, = [v for v in body.splitlines() if 'let appended=' in v]
call = line.split('=',1)[1]
invalid = call.replace('edit used: used.as_mut_slice()', 'edit used: used.as_mut_slice().take_mut(4)')
short = call.replace('edit rows: rows.as_mut_slice()', 'edit rows: rows.as_mut_slice().take_mut(limit)')
assert short != call and invalid != call
body = body.replace(line, f'''		var prior: FixedArray[u32, 5]=fixed_new()
		prior[0]=used[0]
		prior[1]=used[1]
		prior[2]=used[2]
		prior[3]=used[3]
		prior[4]=used[4]
		if {invalid}!=-2: return false
		let limit=prior[0]+6
		if {short}!=-1: return false
		if prior[0]!=used[0]: return false
		if prior[1]!=used[1]: return false
		if prior[2]!=used[2]: return false
		if prior[3]!=used[3]: return false
		if prior[4]!=used[4]: return false
{line}''')
# Keep the per-tool boundary independent of the counted iteration.
start = body.index('\t\tif i!=used[4]')
end = body.index('\tif not success: return false', start)
step = body[start:end]
buffers = dict(used=32,face=32,data=8,meta=32,sig=32,fields=8,frames=32,order=32,
               work=32,tmp=8,digest=8,err=8,scan=8,rows=32,buf=8)
arg = 'i: u32, plan,maxima: Slice[u32], text,answer,columns: Slice[u8], success: bool'
call = 'i:,plan:,maxima:,text:,answer:,columns:,success:'
for name,bits in buffers.items():
    arg+=f', edit {name}: Slice[u{bits}]'
    call+=f', edit {name}: {name}.as_mut_slice()'
    for mode in ('as_slice','as_mut_slice'):
        step=step.replace(f'{name}.{mode}()', name)
step=step.replace('if d<0: return not success and d==-10-as_i64(answer.len) and err.eq_at(0,answer)',
                  'if d<0:\n\t\t\tif not success and d==-10-as_i64(answer.len) and err.eq_at(0,answer): return 2\n\t\t\treturn false')
assert 'return 2' in step
step='\n'.join(line[1:] for line in step.replace('return false','return 0').splitlines())
body=(body[:start]+f'\t\tlet turn=cli_check_turn({call})\n\t\tif turn!=1: return turn==2\n'+body[end:]
      +f'\nfn cli_check_turn({arg}) -> u32:\n\tfacets no_gc, fuel\n{step}\n\treturn 1\n')
start = body.index('\tif columns.len>scan.len:')
end = body.index('\tvar face:',start)
body=(body[:start]+'\tif not cli_scan_copy(columns:,edit scan: scan.as_mut_slice()): return false\n'
      +body[end:]+'''\nfn cli_scan_copy(columns: Slice[u8], edit scan: Slice[u8]) -> bool:
	facets no_gc, fuel
	if columns.len>scan.len: return false
	let n=columns.len
	for i in 0..<n: scan[i]=columns[i]
	return true
''')
# Materialize each possible turn for this fixed set of recorded plans.
# The explicit bound is computed from all plans, never a case filter.
def tool_count(line):
    b=bytes.fromhex(line.split('\t',1)[0])
    return (int.from_bytes(b[28:32],'little')-int.from_bytes(b[24:28],'little'))//11
limit=max(map(tool_count,Path('manifest.tsv').read_text().splitlines()))
start=body.index('\tfor i in 0..<ntools:')
end=body.index('\tif not success: return false',start)
turn=body[start:end].split('\n',1)[1]
turns=''.join(f'\tif ntools>{i}:\n\t\tlet i: u32={i}\n'+turn for i in range(limit))
body=body[:start]+f'\tif ntools>{limit}: return false\n'+turns+body[end:]
# Keep the fixture stack below Wasm's single-frame bound. The original
# replay still uses the original larger loans and identical assertions.
for key,old,new in [('words',1024,384),('rows',6144,3072),('buf',12288,6144),
                    ('frames',4096,2048),('tmp',16384,6144),('scan',4096,1024)]:
    old_decl,=[v for v in body.splitlines() if v.startswith(f'\tvar {key}: FixedArray') and f', {old}]' in v]
    body=body.replace(old_decl,old_decl.replace(f', {old}]',f', {new}]'))
# Include invalid successful-writer answers that a valid source Plan
# cannot produce. None may publish a prefix or advance the tool counter.
checks="""
pub fn test_cli_transaction_refusal() -> bool:
	facets no_gc, fuel
	var used: FixedArray[u32,5]=fixed_new()
	var staged: FixedArray[u32,5]=fixed_new()
	var rows: FixedArray[u32,102]=fixed_new()
	staged[0]=96
	staged[4]=1
	if cli_commit_checked(edit used: used.as_mut_slice(),staged: staged.as_slice(),rows: rows.as_slice(),result: 0)!= -2: return false
	if cli_commit_checked(edit used: used.as_mut_slice(),staged: staged.as_slice(),rows: rows.as_slice(),result: 96)!= -2: return false
	rows[0]=7
	rows[5]=96
	for i in 0..<15:
		let at=6+i*6
		rows[at]=1
		rows[at+5]=at+6
	staged[0]=102
	if cli_commit_checked(edit used: used.as_mut_slice(),staged: staged.as_slice(),rows: rows.as_slice(),result: 102)!= -2: return false
	if used[0]!=0 or used[4]!=0: return false
	staged[0]=96
	if cli_commit_checked(edit used: used.as_mut_slice(),staged: staged.as_slice(),rows: rows.as_slice(),result: 96)!=96: return false
	return used[0]==96 and used[4]==1
"""
Path('commit_test.lsrk').write_text('\n'.join([body,unpack,checks,*cases]))
