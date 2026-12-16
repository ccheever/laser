import shutil
from group_runner import rustc,run,oracle,rust,work
from tree import literal

def placements(replay,vectors):
    # schema() has staged the exact activity inputs from activity_tests.rs.
    src=(rust/'contract/cli/src/snapshot/activities.rs').read_text()
    (work/'slot_body.rs').write_text(src[src.index('pub(super) fn placements('):src.index('fn state_type(')].replace('pub(super) fn','fn'))
    shutil.copyfile(oracle/'adapter/placements.rs',work/'placement_table.rs')
    shutil.copyfile(oracle/'placements.rs',work/'placements.rs')
    rustc('placements','slots',deps=('exact_plan','contract_syntax','serde_json'))
    data=run(2,'slots',['./slots'])
    vectors('placements/slots',data)
    body='from "placements.lsrk" import cli_activity_placements, cli_placement_rows\n'
    for i,row in enumerate(data.splitlines()):
        nodes,offsets,text,answer=row.split('\t')
        body+=f'pub fn test_cli_slots_{i}() -> bool:\n'
        for name,words in [('nodes',nodes),('offsets',offsets)]:
            vals=words.split(',')
            body+=f'\tvar {name}: FixedArray[u32, {len(vals)}]=fixed_new()\n'
            for j,x in enumerate(vals):
                if x!='0': body+=f'\t{name}[{j}]={x}\n'
        body+='\tvar dst: FixedArray[u32, 16]=fixed_new()\n'
        body+=f'\tlet text={literal(bytes.fromhex(text))}\n'
        args='nodes: nodes.as_slice(), offsets: offsets.as_slice(), text:, edit dst: dst.as_mut_slice()'
        if answer=='-4':
            body+=f'\treturn cli_activity_placements({args})==-4 and dst[1]==0\n'
            continue
        if offsets=='0':
            for n,expected in [(7,-3),(8,8)]:
                limited=args.replace('edit dst:',f'limit: {n}, edit dst:')
                body+=f'\tif cli_placement_rows({limited})!={expected}: return false\n'
        if not i:
            for key,n,status in [('nodes',1,-2),('offsets',0,-2),('offsets',1,-2),('dst',15,-1)]:
                part=key+('.as_mut_slice()' if key=='dst' else '.as_slice()')
                short=args.replace(part,part+('.take_mut(' if key=='dst' else '.take(')+str(n)+')')
                body+=f'\tif cli_activity_placements({short})!={status}: return false\n'
            body+=f'\toffsets[0]=1\n\tif cli_activity_placements({args})!=-2: return false\n\toffsets[0]=0\n'
            body+=f'\toffsets[1]=4294967295\n\tif cli_activity_placements({args})!=-2: return false\n\toffsets[1]={offsets.split(",")[1]}\n'
        body+=f'\tif cli_activity_placements({args})!=8: return false\n'
        for j,x in enumerate(answer.split(',')):
            body+=f'\tif dst[{j}]!={x}: return false\n'
        body+='\treturn true\n'
    replay('placements',body)
