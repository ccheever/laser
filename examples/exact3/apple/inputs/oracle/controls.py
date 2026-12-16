"""Per-entry negative controls for the three complete source files."""
import os,re
from adapter.install import replace

# A valid call for the negative variant that consults K but returns the
# original Rust answer. The live variant uses the real caller arguments.
probes={
    'ai_session':'0,true','ai_clock':'0','ai_interval':'true,0.,1.,&mut [0]',
    'ai_issue':'true,true,true,false','ai_recorded':'0,1','ai_turn':'2,true','ai_ran':'false,true',
    'ai_arm':'true,1.,0.,0.,&mut [0;2]','ai_callback':'false,true,true',
    'ai_batch':'false,false,0,1','ai_take':'true,true,1','ai_commands':'15,0',
}

def inject(text,name,body):
    # Extract before replacing. The original branch runs the same effects
    # as the stock program, with the selected K result deliberately unused.
    start=re.search(r'^( *)[^\n]*?\bfn '+name+r'\b[^\{]*\{',text,re.M)
    end=text.index('\n'+start[1]+'}',start.end())
    stock=text[start.end():end]
    match=re.search(r'crate::k::(ai_\w+)\(.*?\)\.unwrap\(\)',body,re.S)
    assert match,name
    symbol=match[1]
    probe='crate::k::'+symbol+'('+probes[symbol]+').unwrap()'
    if symbol=='ai_arm':
        # Change the actual timing output. Clearing presence could instead
        # abort a caller which already obtained an armed token.
        marker='ok.then('
        assert marker in body
        body=body.replace(marker,'if corrupt {pair[1]^=1;}\n'+marker)
    else:
        body=body[:match.start()]+'{let answer='+match[0]+';if corrupt {Default::default()} else {answer}}'+body[match.end():]
    code=f'''let corrupt=std::env::var("AI_CORRUPT").as_deref()==Ok("{name}");
if cfg!(ai_rust_body="{name}") {{
    let ignored={probe};
    std::hint::black_box(ignored);
    {stock}
}} else {{
    {body}
}}'''
    return replace(text,name,code)

def verify(run,exe,entries,reference,args):
    # Build a separate variant per entry with all other adapters intact.
    def depends(binary):
        trace=run(binary).splitlines()
        assert trace!=reference,'adapter ignored the K result'
    refused=[]
    variant=exe.with_name(exe.name+'_substitution')
    for name in entries:
        run(*args,'--cfg',f'ai_rust_body="{name}"','-o',variant)
        assert run(variant).splitlines()==reference,('invalid Rust substitution',name)
        os.environ['AI_CORRUPT']=name
        try:
            depends(exe)
            try: depends(variant)
            except AssertionError as e:
                assert str(e)=='adapter ignored the K result'
                refused.append(name)
            else: raise AssertionError(('accepted Rust substitution',name))
        finally:
            del os.environ['AI_CORRUPT']
    assert refused and len(refused)==len(set(entries))
    return dict(entries=len(entries),refused=len(refused),names=refused)
