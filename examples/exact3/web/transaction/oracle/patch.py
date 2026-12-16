import re,json
from pathlib import Path

def inputs(src):
    raw=(src/'tx_patch.rs').read_text()
    body=raw.split('#[cfg(test)]')[0]
    literals=[json.loads(x) for x in re.findall(r'"(?:[^"\\]|\\.)*"',re.sub(r'\\\n\s*','',body))]
    invalid=re.search(r'let invalid = "(.*?)"',raw)[1]
    yield invalid,0,0,'','','',''
    lazy=(src/'tx_lazy.rs').read_text().split('fn seeded_tx_wire_cold_patch')[1]
    dom=re.search(r'let dom = "(.*?)";',lazy)[1]
    args=re.findall(r'"([^"]*)"',lazy.split('wire_cold_patch(')[1].split('\n        )')[0])
    yield dom,1,0,*args
    stable='let cursor=parent.firstElementChild,focus;'
    yield stable*2,0,1,'','','',''
    for case in range(8):
        graph=case&1
        head=(case>>1)&1
        routed=case>>2
        pre=literals[9-graph]
        if case==3:pre=pre.replace('let cursor=parent.firstElementChild;',stable)
        placement='place();' if case!=4 else ''
        mount='mount();' if head else ''
        remove=['','drop();','for(const node of old.values()){{retire();}}'][case%3]
        after='finish();' if routed else ''
        loop=literals[12].format(placement=placement) if graph else literals[13]
        text=literals[29] if graph else ''
        attrs=literals[21]
        children=literals[22]
        update=literals[27]
        tail='}'+remove+after+'}'
        dom=pre+loop+mount+'hook();}'+attrs+update+'}'+text+children+literals[31]*2+placement+'done();'+tail
        yield dom,head,routed,mount,placement,remove,after
        if case in (0,1):
            # Keep both anchors in sync so the Rust answer reaches the tail.
            prefix='for(const node of old.values())'
            for m,d in [('x',''),('','x'),('',prefix[:-1]),('',prefix),('',prefix+';'),('',prefix+'{{}}')]:
                changed=dom[:-len(tail)].replace(loop+'hook();',loop+m+'hook();')+'}'+d+after+'}'
                yield changed,head,routed,m,placement,d,after
            for hook in (pre,loop,attrs,children,update,tail):
                yield dom.replace(hook,'!'),head,routed,mount,placement,remove,after
            for hook in (pre,loop,attrs,update,text):
                if hook: yield dom+hook,head,routed,mount,placement,remove,after

def harvest(src,work,parts):
    body=(src/'tx_patch.rs').read_text()
    replace=re.search(r'(?ms)^pub\(crate\) fn replace_once\(.*?^}',(src/'events.rs').read_text())[0]
    cursor=re.search(r'(?m)^pub.*const STABLE_CURSOR:.*$',(src/'viewport_list.rs').read_text())[0]
    parts.extend(['mod events {'+replace+'}', 'mod viewport_list {'+cursor+'}',body[body.index('pub(crate) fn wire_cold_patch'):body.index('#[cfg(test)]')]])
    rows=['\t'.join(map(str,x)) for x in inputs(src)]
    (work/'patch.in').write_text('\n'.join(rows)+'\n')

def tests():
    for i,row in enumerate(Path('oracle/patch.tsv').read_text().splitlines()):
        dom,h,r,m,p,d,a,answer=row.split('\t')
        code=0
        if answer.startswith('!'):
            err=answer[1:]
            if 'exactly one' in err:
                key=err.split('"')[1]
                code=next(-j for j,x in enumerate(['let cursor','function patch(parent,rows){if','function patch(parent,rows){const','for(const row','unused','unused','for(const [name','if(node.getAttribute','if(row.text'],3) if key.startswith(x))
            else:code={'attrs loop':-7,'children patch':-8,'patch tail end':-12,'patch placement':-13}[err.split('missing ')[1]]
        if code:
            check=f"""if n!={code}: return false
	let size=web_transaction_patch_error(code: n, key: key.as_slice(), mount: b{json.dumps(m)}, placement: b{json.dumps(p)}, edit anchor: tmp.as_mut_slice(), edit dst: dst.as_mut_slice())
	return size=={len(err.encode())} and dst.as_slice().eq_at(0,b{json.dumps(err)})"""
        else:
            check=f"return n=={len(answer.encode())} and dst.as_slice().eq_at(0,b{json.dumps(answer)})"
        yield f'''pub fn test_web_transaction_patch_{i}() -> bool:
	facets fuel
	var dst: FixedArray[u8,8192]=fixed_new()
	var key: FixedArray[u8,2048]=fixed_new()
	var tmp: FixedArray[u8,4096]=fixed_new()
	let n=web_transaction_wire_cold_patch(dom: b{json.dumps(dom)}, has_head: {['false','true'][int(h)]}, routed_rows: {['false','true'][int(r)]}, mount: b{json.dumps(m)}, placement: b{json.dumps(p)}, remove: b{json.dumps(d)}, after_patch: b{json.dumps(a)}, edit dst: dst.as_mut_slice(), edit key: key.as_mut_slice(), edit tmp: tmp.as_mut_slice())
	{check}
'''
