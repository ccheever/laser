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
transaction="""
pub fn test_cli_transaction_refusal() -> bool:
	facets no_gc, fuel
	var used: FixedArray[u32,5]=fixed_new()
	var staged: FixedArray[u32,5]=fixed_new()
	var rows: FixedArray[u32,102]=fixed_new()
	staged[0]=96
	staged[4]=1
	if cli_commit_checked(edit used: used.as_mut_slice(),staged: staged.as_slice(),rows: rows.as_slice(),result: 0,has_face: true)!= -2: return false
	if cli_commit_checked(edit used: used.as_mut_slice(),staged: staged.as_slice(),rows: rows.as_slice(),result: 96,has_face: true)!= -2: return false
	rows[0]=7
	rows[5]=96
	for i in 0..<15:
		let at=6+i*6
		rows[at]=1
		rows[at+5]=at+6
	if cli_commit_checked(edit used: used.as_mut_slice(),staged: staged.as_slice(),rows: rows.as_slice(),result: 96,has_face: false)!= -2: return false
	staged[0]=102
	if cli_commit_checked(edit used: used.as_mut_slice(),staged: staged.as_slice(),rows: rows.as_slice(),result: 102,has_face: true)!= -2: return false
	if used[0]!=0 or used[4]!=0: return false
	staged[0]=96
	if cli_commit_checked(edit used: used.as_mut_slice(),staged: staged.as_slice(),rows: rows.as_slice(),result: 96,has_face: true)!=96: return false
	return used[0]==96 and used[4]==1
"""

for module in ('routes','tool_schema','schema','agent_manifest'):
    body=head
    if module=='agent_manifest':
        # Exercise admission before a valid append. The truncated directory
        # and a short face tree must both leave this ordinal available.
        prepare=head.split('let d=')[1].splitlines()[0]
        short=prepare.replace('face.as_mut_slice()', 'face.as_mut_slice().take_mut(5)')
        body=body.replace('if d>0:\n\t\t\tif cli_prepare_face',
                          f'if d>0:\n\t\t\tif {short}!=-1: return false\n\t\t\tif cli_prepare_face')
        # An exact-size retry must rewrite every byte of a refusal.
        # Otherwise the initial, larger loan could mask omitted bytes.
        exact='if '+prepare.replace('err.as_mut_slice()', 'err.as_mut_slice().take_mut(answer.len)')+'!=d: return false'
        assert body.count(exact)==1
        body=body.replace(exact, """var poison: u32=0
			while poison<answer.len:
				err[poison]=255
				poison+=1
			"""+exact)
        append=head.split('let appended=')[1].splitlines()[0]
        checks=[]
        for short_plan in ('plan.take(7)', 'plan.take(pn-1)'):
            call=append.replace('plan:,', 'plan: '+short_plan+',')
            checks.append('if '+call+'!=-2: return false')
        bad_cursor=append.replace('edit used: used.as_mut_slice()', 'edit used: used.as_mut_slice().take_mut(4)')
        assert bad_cursor!=append
        checks.append('if '+bad_cursor+'!=-2: return false')
        body=body.replace('let appended=', '\n\t\t'.join(checks)+'\n\t\tlet appended=')
        body=body.replace('cli_prepare_face, cli_append_tool, cli_manifest_finish', 'cli_prepare_face, cli_append_tool, cli_manifest_finish, cli_commit_checked')
        body+=transaction
    Path(module+'_test.lsrk').write_text('\n'.join([body,unpack,*cases]))
