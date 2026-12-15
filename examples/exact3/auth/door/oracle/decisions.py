def decision(i,kind,args,lit):
    if kind=='error':
        name,unstored,http,retry,expected=args
        body=f'return (ad_commit(again: true, code: b"{name}")==1)=={unstored} and ad_retryable(http: {http}, retryable: {retry})=={expected}'
    if kind=='spent':
        state,spent,cancelled=args
        body=f'return ad_spend({state})=={spent} and ad_cancelled({state})=={cancelled}'
    if kind=='classified':
        name,v,expected=args
        body=f'return ad_credentialed(name: {lit(name)}, value: {lit(v)})=={expected}'
    if kind=='scrub':
        tag,expected=args
        body=f'''var dst: FixedArray[u8, 64]=fixed_new()
	let n=ad_scrubbed(kind: {tag}, edit dst: dst.as_mut_slice())
	return n=={len(expected)//2} and dst.as_slice().eq_at(0, {lit(expected)})'''
    return f'pub fn test_ad_{i}() -> bool:\n\t{body}\n'

def original(door):
    import re,shutil
    from pathlib import Path
    mod=door/'examples/decisions'
    mod.mkdir()
    shutil.copy('oracle/decisions.rs',mod/'mod.rs')
    parts=[]
    for file,names in [('work',['credentialed','scrubbed']),('shared',['unstored']),('refresh',['spend','retryable'])]:
        text=(door/'src'/(file+'.rs')).read_text()
        for name in names:
            start=text.index('fn '+name+'(')
            parts.append(text[start:text.index('\n}',start)+2])
        if file=='refresh':
            parts.extend(re.findall(r'^const (?:CANCELLED|SPENT): u8 = .*?;',text,re.M))
    (mod/'original.inc').write_text('\n'.join(parts))
