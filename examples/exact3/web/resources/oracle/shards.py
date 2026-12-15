"""Give the original Rust format strings identifiers containing brace pairs."""
import os, json
from pathlib import Path as P
from adapter.fragments import formats

vectors=P('oracle/fragments.tsv')

def harvest(work,run,mode):
    source=P(os.environ['RUST_TREE'])/'web/src/resource.rs'
    code=['fn main() {']
    for i,(fmt,args) in enumerate(formats(source.read_text())):
        code.append('{')
        for name in args: code.append('let '+name+'="'+name+'{0}δ";')
        code.append('let args=['+','.join(args)+'];')
        code.append('let value=format!('+json.dumps(fmt)+');')
        code.append('println!("{}\\t{}\\t{}",'+str(i)+',args.join("|"),value);}')
    code.append('}')
    (work/'fragments.rs').write_text('\n'.join(code))
    run('rustc','--edition=2021',work/'fragments.rs','-o',work/'fragments')
    result=run(work/'fragments')
    if mode=='harvest': vectors.write_text(result)
    assert vectors.read_text()==result

def cases(lit):
    for row in vectors.read_text().splitlines():
        code,args,ans=row.split('\t')
        expected=ans.encode()
        parts=[a.encode() for a in args.split('|')]
        packed=b''.join(len(a).to_bytes(4,'little')+a for a in parts)
        yield f'''pub fn test_web_resources_fragment_{code}() -> bool:
	facets no_gc, fuel
	var dst: FixedArray[u8,{len(expected)}]=fixed_new()
	let args={lit(packed)}
	if web_resource_fragment(code: {code}, args:, edit dst: dst.as_mut_slice())!={len(expected)}: return false
	if not dst.as_slice().eq_at(0,{lit(expected)}): return false
	return web_resource_fragment(code: {code}, args:, edit dst: dst.as_mut_slice().take_mut({len(expected)-1}))==-1
'''
