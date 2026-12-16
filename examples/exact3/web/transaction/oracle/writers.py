"""Use verbatim private Rust bodies. Only plan fields actually read here are modeled."""
import json,re,shutil
from pathlib import Path

def harvest(src,work):
    def read(name):return (src/(name+'.rs')).read_text()
    def body(module,kind,name):
        return re.search(r'(?ms)^(?:pub(?:\(\w+\))? )?'+kind+' '+name+r'\b.*?^}$',read(module))[0]
    def function(module,name):return body(module,'fn',name)
    cache=read('activation_cache')
    eligible=re.search(r'(?ms)^    pub\(crate\) fn eligible\(.*?^    }$',cache)[0]
    route=re.search(r'(?ms)^impl TxRouteCache .*?^}$',cache)[0]
    lazy=read('tx_lazy')
    wake=read('tx_wake')
    opt=read('tx_opt')
    shutil.copyfile(src/'region-verified.js',work/'region-verified.js')
    anchors=re.findall(r'\(\s*("(?:[^"\\]|\\.)*"),\s*"(?:[^"\\]|\\.)*"',opt.split('fn prune_dead_mutation_runtime')[1].split('fn strip_adopt_fn')[0])
    base='|'.join(dict.fromkeys(json.loads(a) for a in anchors))
    (work/'runtime.in').write_text(base)
    shutil.copyfile(src/'route-url-encode.js',work/'route-url-encode.js')
    region=read("region_tx")
    a=region.index("        let preinstalled_css =")
    b=region.index("        if defer_nav {",a)
    emit=region[a:b]
    a=region.index("    let total_w:")
    b=region.index("\n}",a)
    weight=region[a:b]
    return '\n'.join([
        'use std::collections::{BTreeMap,HashMap};',
        'fn verified_script()->String{include_str!("region-verified.js").lines().map(str::trim).collect()}',
        'impl ActivationCache {'+eligible+'}',
        '#[derive(Default)]',body('activation_cache','struct','TxRouteCache'),route,
        'const TX_COLD_NAV_MARK:&str="/*tx.cold.nav*/";',
        *[function('tx_opt',name) for name in ('mutation_row','emit_cold_boot','cold_nav_core','cold_nav_intercept','build_nav_module','no_delivery_routed')],
        'mod resource {pub mod sources {pub(crate) fn platforms(_: &crate::Plan)->bool{false}}'+function('resource','quote')+'}',
        'fn weight(weights:Vec<usize>,codes:Vec<usize>)->bool{'+weight+'}',
        function('region_tx','extract_inlined_classes'),
        'const TX_VAL_MARK:&str="/*tx.region.val*/";',
        'fn region_writer(html:&str,doc:&TxDoc,nav_path:Option<String>,any_hoisted_mutations:bool,any_dynamic_validators:bool)->String{',
        'let doc_has_keep=html.contains(",keep:1}");let context_literal="ctx";let url_map_json="{}";let sibling_paths=BTreeMap::from([("x","/x")]);',
        'let verify_js:String=include_str!("region-verified.js").lines().map(str::trim).collect();',
        emit,'patched}',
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
    gates_emitted=False
    for i,line in enumerate(Path('oracle/writers.jsonl').read_text().splitlines()):
        kind,raw,flags,expected,path,sri,extra=json.loads(line)
        b=['true' if x else 'false' for x in flags]
        setup=''
        check=''
        if kind=='weight':
            yield f'''pub fn test_web_transaction_weight_{i}() -> bool:
	facets fuel
	var weights: FixedArray[u64,2]=fixed_new()
	var codes: FixedArray[u64,2]=fixed_new()
	weights[0]={flags[0]}
	weights[1]={flags[1]}
	codes[0]={flags[2]}
	return web_transaction_worth_splitting(weights: weights.as_slice(), codes: codes.as_slice())=={str(expected).lower()}
'''
            continue
        if kind=='cache_gate':
            fields='development paint edits sites embed fragment cold_region'.split()
            args=', '.join(k+': '+v for k,v in zip(fields,b))
            yield f"""pub fn test_web_transaction_cache_gate_{i}() -> bool:
	return web_activation_cache_eligible({args})=={str(expected).lower()}
"""
            continue
        if kind=='route_cache':
            lines=[f'pub fn test_web_transaction_route_history_{i}() -> bool:', '\tfacets fuel',
                   '\tvar table: FixedArray[u32,24]=fixed_new()', '\tvar state: FixedArray[u32,1]=fixed_new()']
            for (split,arms,candidate),(hit,computed,size) in zip(flags,expected):
                call=f'web_transaction_route_get(edit table: table.as_mut_slice(), edit state: state.as_mut_slice(), split: {str(split).lower()}, arms: {arms}, candidate: '
                lines.append(f'\tif {call}0)!={0 if computed else hit}: return false')
                if computed: lines.append(f'\tif {call}{candidate})!={hit}: return false')
                lines.append(f'\tif state[0]!={size}: return false')
            yield '\n'.join(lines+['\treturn true',''])
            continue
        if kind=='apply':
            call=f'web_transaction_apply_write(empty: {b[0]},newest: {b[1]},no_resources: {b[2]},edit dst: dst.as_mut_slice())'
        elif kind=='row':
            setup='\tvar refs: FixedArray[u32,2]=fixed_new()\n\trefs[0]=10\n'
            variant=flags[0]
            call=f'web_transaction_mutation_row(slot: 42,mode: {max(0,variant-1)},compact: {str(variant==0).lower()},dormant: false,refs: refs.as_slice().take({0 if variant==1 else 2}),then_fn: b"null",decoder: b"v",edit dst: dst.as_mut_slice())'
        elif kind=='boot':
            call=f'web_transaction_emit_cold_boot(hydrate: {b[0]},edit dst: dst.as_mut_slice())'
        elif kind=='core':
            setup='\tvar ends: FixedArray[u32,2]=fixed_new()\n\tends[0]=3\n\tends[1]=6\n'
            call=f'web_transaction_cold_nav_core(session: {lit(raw)},roots: {lit(extra)},ends: ends.as_slice(),expanded: {b[0]},dynamic: {b[1]},edit dst: dst.as_mut_slice())'
        elif kind=='intercept':
            call=f'web_transaction_cold_nav_intercept(authored: {b[0]},edit dst: dst.as_mut_slice())'
        elif kind=='module':
            setup='\tvar tmp: FixedArray[u8,4096]=fixed_new()\n'
            call=f'web_transaction_build_nav_module(full: {lit(raw)},prelude: b"pre;",href: b"function routeHref(){{}}",edit dst: dst.as_mut_slice(),edit tmp: tmp.as_mut_slice())'
            if flags:
                check=f'\treturn n=={flags[0]}\n'
                yield f'''pub fn test_web_transaction_nav_refusal_{i}() -> bool:
	facets fuel
	var dst: FixedArray[u8,4096]=fixed_new()
{setup}	let n={call}
{check}'''
                continue
        elif kind=='region':
            setup='\tvar tmp: FixedArray[u8,8192]=fixed_new()\n\tvar pairs: FixedArray[u32,4]=fixed_new()\n\tpairs[1]=1\n\tpairs[2]=1\n\tpairs[3]=2\n'
            call=f'web_region_tx_emit(html: {lit(raw)}, route: b"home", context: b"ctx", store: b"x/x", pairs: pairs.as_slice(), nav_path: {lit(path)}, urls: b"{{}}", init: b"", tabs: {b[0]}, validators: {b[1]}, mutations: {b[2]}, defer: false, edit dst: dst.as_mut_slice(), edit tmp: tmp.as_mut_slice())'
        elif kind=='wrap':
            call=f'web_transaction_wrap_document(html: {lit(raw)}, payload: b"", path: {lit(path)}, sri: {lit(sri)}, first: {flags[0]}, end: {flags[1]}, parameterize: {b[2]}, edit dst: dst.as_mut_slice())'
        elif kind=='runtime':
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
                if path:
                    setup+='\tvar url: FixedArray[u8,55]=fixed_new()\n'
                    check+=f'\tif web_transaction_boot_url(path: path.as_slice(),edit dst: url.as_mut_slice())!=55 or not url.as_slice().eq_at(0,{lit("/"+path)}): return false\n'
                if extra: check+=f'\tif info[0]!={len(extra.encode())} or not boot.as_slice().eq_at(0,{lit(extra)}): return false\n'
                call=f'web_transaction_maybe_defer_boot(html: {lit(raw)}, defer_nav: {b[0]}, tabs: {b[1]}, reactive: {b[2]}, handlers: {b[3]}, timers: false, resources: false, events: false, tools: false, sequences: false, drawings: false, media: false, modules: false, window: false, store: b"/xsri", pairs: pairs.as_slice(), edit dst: dst.as_mut_slice(), edit boot: boot.as_mut_slice(), edit path: path.as_mut_slice(), edit sri: sri.as_mut_slice(), edit sizes: info.as_mut_slice())'
            else: raise ValueError(kind)
        if kind=='wake' and path and raw.startswith('p'*513):
            # Enough for the loader, one byte too short for the raw prefix.
            yield f"""pub fn test_web_transaction_prefix_capacity() -> bool:
	facets fuel
	var dst: FixedArray[u8,512]=fixed_new()
{setup}	return {call}==-1
"""
        if kind=='wake' and path and not flags[3] and not gates_emitted:
            gates_emitted=True
            for gate in ['timers','resources','events','tools','sequences','drawings','media','modules','window']:
                refuse=call.replace(gate+': false',gate+': true')
                yield f'''pub fn test_web_transaction_wake_{gate}() -> bool:
	facets fuel
	var dst: FixedArray[u8,4096]=fixed_new()
{setup}	return {refuse}==0
'''
        yield f'''pub fn test_web_transaction_{kind}_{i}() -> bool:
	facets fuel
	var dst: FixedArray[u8,24576]=fixed_new()
{setup}	let n={call}
{check}	return n=={len(expected.encode())} and dst.as_slice().eq_at(0,{lit(expected)})
'''
