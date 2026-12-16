import shutil
from group_runner import work,rust,oracle,rustc,run,evidence

def literal(s):
    return 'b"'+''.join('\\x%02x'%i for i in s)+'"'

def tree(replay,vectors):
    src=rust/'contract/cli/src/snapshot'
    p=(src/'paragraphs.rs').read_text()
    v=(src/'values.rs').read_text()
    (work/'counts.rs').write_text(p[p.index('fn own_run('):p.index('fn children(')]+v[v.index('fn links('):])
    shutil.copyfile(oracle/'adapter/tree.rs',work/'tree_adapter.rs')
    shutil.copyfile(oracle/'tree.rs',work/'tree.rs')
    rustc('tree','counts','-L','native=.','-l','static=tree',deps=('contract_syntax',))
    data=run(2,'counts',['./counts'])
    vectors('tree/counts',data)
    body='from "tree.lsrk" import cli_snapshot_tree\n'
    for n,row in enumerate(data.splitlines()):
        encoded,count=row.split('\t')
        body+=f'pub fn test_cli_tree_{n}() -> bool:\n\treturn cli_snapshot_tree({literal(bytes.fromhex(encoded))})=={count}\n'
    invalid=[[16],[18],[20],[16,20],[16,18,18],[0,18],[19],[21],[21,20],[255],[255,20],[0],
             [17],[17,0,0,0],[17,0,0,0,0],[16,0,20,20]]
    for i,events in enumerate(invalid):
        body+=f'pub fn test_cli_tree_invalid_{i}() -> bool:\n\treturn cli_snapshot_tree({literal(events)})==65536\n'
    replay('tree',body)
    n=int(run(2,'generated_trees',['./counts','sweep']))
    assert n>=1000000
    evidence['rungs']['2'][-1].update(seed=1729,cases=n)
