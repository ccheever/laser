"""Use verbatim private Rust bodies. Only plan fields actually read here are modeled."""
import json,re,shutil
from pathlib import Path

def harvest(src,work):
    def read(name):return (src/(name+'.rs')).read_text()
    def body(module,kind,name):
        return re.search(r'(?ms)^(?:pub(?:\(\w+\))? )?'+kind+' '+name+r'\b.*?^}$',read(module))[0]
    def function(module,name):return body(module,'fn',name)
    lazy=read('tx_lazy')
    wake=read('tx_wake')
    opt=read('tx_opt')
    shutil.copyfile(src/'region-verified.js',work/'region-verified.js')
    anchors=re.findall(r'\(\s*("(?:[^"\\]|\\.)*"),\s*"(?:[^"\\]|\\.)*"',opt.split('fn prune_dead_mutation_runtime')[1].split('fn strip_adopt_fn')[0])
    base='|'.join(dict.fromkeys(json.loads(a) for a in anchors))
    (work/'runtime.in').write_text(base)
    return '\n'.join([
        'use std::collections::BTreeMap;',
        'mod sanitize {'+function('sanitize','escape_inline_script')+'}',
        'mod chunk_api {use sha2::{Digest,Sha256};'+function('chunk_policy','digest')+'}',
        'mod regions {mod cold {'+function('region_cold','digest')+function('region_cold','sri')+'}'+function('regions','sri_of')+'}',
        body('region_tx','struct','TxDoc'),
        wake[wake.index('pub(crate) struct DeferredBoot'):].replace(function('tx_wake','find_tx_script_span'),''),
        body('tx_lazy','enum','BuiltWrap'),
        function('tx_lazy','build_wrap_payload'),function('tx_lazy','apply_external_wrap'),
        function('tx_lazy','build_lazy_door_body'),
        *[function('tx_opt',name) for name in ('newest_only_no_resources','no_resources','apply_write','prune_dead_mutation_runtime','strip_adopt_fn')],
    ])

def lit(s):
    return 'b"'+''.join(chr(b) if 32<=b<=126 and b not in (34,92) else '\\x%02x'%b for b in s.encode())+'"'

def tests():
    for i,line in enumerate(Path('oracle/writers.jsonl').read_text().splitlines()):
        kind,raw,flags,expected,path,sri,extra=json.loads(line)
        b=['true' if x else 'false' for x in flags]
        setup=''
        check=''
        if kind=='runtime':
            modes=['','\\x00','\\x00\\x01'][flags[7]]
            call=f'web_tx_opt(runtime: {lit(raw)}, development: {b[0]}, delivery: {b[1]}, drop_adopt: {b[2]}, split: {b[3]}, single: {b[4]}, resources: {b[5]}, visit: {b[6]}, nodes: {flags[8]}, modes: b"{modes}", edit dst: dst.as_mut_slice())'
        elif kind=='prefix':
            call=f'web_transaction_wake_prefix(prefix: {lit(raw)}, edit dst: dst.as_mut_slice())'
        else:
            setup='\tvar path: FixedArray[u8,54]=fixed_new()\n\tvar sri: FixedArray[u8,51]=fixed_new()\n'
            if path: check=f'\tif not path.as_slice().eq_at(0,{lit(path)}) or not sri.as_slice().eq_at(0,{lit(sri)}): return false\n'
            if kind=='lazy':
                call=f'web_transaction_build_wrap_payload(raw: {lit(raw)}, kept: {lit(extra)}, startup: {b[0]}, external: {b[1]}, routed: {b[2]}, parameterize: false, edit dst: dst.as_mut_slice(), edit path: path.as_mut_slice(), edit sri: sri.as_mut_slice())'
            elif kind=='wake':
                setup+='\tvar boot: FixedArray[u8,20000]=fixed_new()\n\tvar info: FixedArray[u32,1]=fixed_new()\n\tvar pairs: FixedArray[u32,4]=fixed_new()\n\tpairs[1]=2\n\tpairs[2]=2\n\tpairs[3]=3\n'
                if extra: check+=f'\tif info[0]!={len(extra.encode())} or not boot.as_slice().eq_at(0,{lit(extra)}): return false\n'
                call=f'web_transaction_maybe_defer_boot(html: {lit(raw)}, defer_nav: {b[0]}, tabs: {b[1]}, reactive: {b[2]}, handlers: {b[3]}, timers: false, resources: false, events: false, tools: false, sequences: false, drawings: false, media: false, modules: false, window: false, store: b"/xsri", pairs: pairs.as_slice(), edit dst: dst.as_mut_slice(), edit boot: boot.as_mut_slice(), edit path: path.as_mut_slice(), edit sri: sri.as_mut_slice(), edit sizes: info.as_mut_slice())'
            else: raise ValueError(kind)
        yield f'''pub fn test_web_transaction_{kind}_{i}() -> bool:
	facets fuel
	var dst: FixedArray[u8,24576]=fixed_new()
{setup}	let n={call}
{check}	return n=={len(expected.encode())} and dst.as_slice().eq_at(0,{lit(expected)})
'''
