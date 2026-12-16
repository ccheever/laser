from group_runner import work,rust,repo,oracle,rustc,run,evidence
from tree import literal
import os,shutil

def paragraph(build,replay,vectors):
    shutil.copyfile(repo.parent/'shared/shared.lsrk',work/'shared.lsrk')
    build('paragraph')
    src=(rust/'contract/cli/src/snapshot/paragraphs.rs').read_text()
    body=src[src.index('fn live('):src.index('fn inline(')]
    body+='fn sorted(mut errors:Vec<CompileError>)->Vec<u32>{\n'+src[src.index('    errors.sort_by_key'):src.index('    if errors.is_empty()')]+'errors.iter().map(|e|e.index as u32).collect()\n}\n'
    (work/'original_paragraph.rs').write_text(body)
    shutil.copyfile(oracle/'adapter/paragraph.rs',work/'para_adapter.rs')
    shutil.copyfile(oracle/'paragraph.rs',work/'paragraph.rs')
    rustc('paragraph','paragraphs','-L','native=.','-l','static=paragraph',deps=('contract_syntax',))
    data=run(2,'paragraphs',['./paragraphs'])
    vectors('paragraph/diagnostics',data)
    test='from "paragraph.lsrk" import cli_snapshot_live, cli_snapshot_issues\n'
    nums=lambda s:list(map(int,s.split(','))) if s else []
    cases=[(bytes.fromhex(t),live,nums(r),bytes.fromhex(ids),nums(o)) for t,live,r,ids,o in (line.split('\t') for line in data.splitlines())]
    for t in [b'',b'\0\0',b'\2\0',b'\2\0\3',b'\2\0\1',b'\2\0\1\1\0\0\0',b'\2\0\1\1\0\0\0\xff']:
        cases.append((t,'false',[],b'',[]))
    for i,(t,live,r,ids,o) in enumerate(cases):
        n=len(r)//5
        test+=f"""
pub fn test_cli_paragraph_{i}() -> bool:
	var raw: FixedArray[u32, {max(1,len(r))}]=fixed_new()
	var result: FixedArray[u32, {max(1,n)}]=fixed_new()
	if cli_snapshot_live({literal(t)})!={live}: return false
"""
        for j,x in enumerate(r):
            if x: test+=f'\traw[{j}]={x}\n'
        test+=f'\tif cli_snapshot_issues(raw: raw.as_slice().take({len(r)}), ids: {literal(ids)}, edit order: result.as_mut_slice().take_mut({n}))!={len(o)}: return false\n'
        for j,x in enumerate(o): test+=f'\tif result[{j}]!={x}: return false\n'
        test+='\treturn true\n'
    test+="""
pub fn test_cli_issue_errors() -> bool:
	var raw: FixedArray[u32, 10]=fixed_new()
	var o: FixedArray[u32, 2]=fixed_new()
	if cli_snapshot_issues(raw: raw.as_slice().take(9), ids: b"", edit order: o.as_mut_slice())!=-1: return false
	if cli_snapshot_issues(raw: raw.as_slice(), ids: b"", edit order: o.as_mut_slice().take_mut(1))!=-1: return false
	if cli_snapshot_issues(raw: raw.as_slice(), ids: b"a", edit order: o.as_mut_slice())!=-1: return false
	raw[4]=1
	if cli_snapshot_issues(raw: raw.as_slice(), ids: b"", edit order: o.as_mut_slice())!=-1: return false
	if cli_snapshot_issues(raw: raw.as_slice(), ids: b"a", edit order: o.as_mut_slice())!=-1: return false
	raw[9]=1
	return cli_snapshot_issues(raw: raw.as_slice(), ids: b"\\xff", edit order: o.as_mut_slice())==-1
"""
    replay('paragraph',test)
    limit=int(os.getenv('SNAPSHOT_ITERATE','1000000'))
    assert int(run(2,'generated_paragraphs',['./paragraphs',str(limit)]))==limit
    evidence['rungs']['2'][-1].update(cases=limit,seed=812,comparisons=['formats','diagnostic order'])
