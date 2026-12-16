from pathlib import Path
here=Path(__file__).parent
def generated(cargo,ex,stage,env):
    f=ex/'tree_generated.rs'
    f.write_text((here/'graph.inc').read_text()+'\n'+(here/'attributes.inc').read_text()+'\nuse std::sync::OnceLock;\n'+(here/'grammar.rs').read_text())
    try:
        out=cargo('stock','run','-p','exact-kernel-style','--example',f.stem,env=env)
    finally:
        f.unlink(missing_ok=True)
    ok,bad,queries,found,wide,props,replacements,misses=map(int,out.split())
    assert ok+bad==queries>=1000000 and min(ok,bad,found)>0 and wide>65535
    assert props>=1000000 and 0<misses<props and 0<replacements<props
    stage['properties']=dict(writes=props,queries=props,replacements=replacements,misses=misses,seed='746eb2134623aa97')
    stage['tree_generated']=dict(per_entry=queries,accepted=dict(apply=ok,matches=found),
        refused=bad,seed='67ab0921d51d2c19',wide_children=wide)
    print('tree',out.strip(),flush=True)
