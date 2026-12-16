"""Test whether each grid binding can influence a public answer."""
from pathlib import Path
import os,re,shutil,subprocess
here=Path(__file__).resolve().parent

def instrument(path):
    # Alter the result *after* the native library has executed. Keep
    # output slice writes. The table probe changes only a published flag.
    pattern=r'(?ms)^pub fn (ks_(?:style_)?grid_\w+)\(.*?^    Ok\(out_ret\)\n}'
    def change(m):
        key=m[1]
        fault='return Ok(Default::default());'
        if key=='ks_grid_store':fault='out_ret.state.finite ^= 1;'
        body=f'''    static ALTER: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *ALTER.get_or_init(|| std::env::var("KS_GRID_ALTER").as_deref()==Ok("{key}")) {{
        {fault}
    }}
'''
        return m[0].replace('    Ok(out_ret)',body+'    Ok(out_ret)')
    src,n=re.subn(pattern,change,path.read_text())
    assert n>0
    path.write_text(src)

def verify(lead,env,keys):
    for folder,flags in (('stock',None),('integrated',env)):
        p=lead.work/folder/'kernel/style/examples/grid_challenge.rs'
        shutil.copy(here/'challenge.rs',p)
        lead.cargo(folder,'build','-p','exact-kernel-style','--example',p.stem,env=flags)
    stock=lead.target/'stock/release/examples/grid_challenge'
    app=lead.target/'integrated/release/examples/grid_challenge'
    trace=lead.work/'observed'
    checked=[]
    for key in keys:
        expected=lead.run(stock,key)
        assert expected and lead.run(app,key)==expected,key
        def sensitive(substitute):
            trace.unlink(missing_ok=True)
            result=lead.run(app,key,*([stock] if substitute else []),
                            env=dict(KS_GRID_ALTER=key,KS_TRACE_PATH=str(trace)))
            assert key in trace.read_text().splitlines(),key
            return result!=expected
        assert sensitive(False),('unobserved result',key)
        assert not sensitive(True),('stock substitution escaped',key)
        checked.append(key)
    return checked
