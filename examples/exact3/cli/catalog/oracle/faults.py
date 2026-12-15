def mutations(run,body,tests):
    seeds=[
        ('tool','x22exact\\x22,\\x22verbs','x22wrong\\x22,\\x22verbs',0),
        ('count','let verbs=g.read_u32_le(g.read_u32_le(4))','let verbs=g.read_u32_le(g.read_u32_le(4))+1',1),
        ('version text',' diagnostic ids)',' ids)',0),
        ('top','else: size=xcli_top(data: g, edit dst: text)','else: size=0',2),
        ('selected','size=xcli_verb(data: g, row: op, edit dst: text)','size=xcli_top(data: g, edit dst: text)',4),
        ('absent','else: xcli_p_b(edit d: dst, edit p:, s: b"null")','else: xcli_p_b(edit d: dst, edit p:, s: b"true")',3),
        ('unknown','let at=xcli_target_at(line:, target:)','let at: u32=1',56),
        ('short','if size>as_u64(text.len): return -1','if size<as_u64(text.len): return -1',2),
    ]
    results=[]
    for name,before,after,case in seeds:
        assert body.count(before)==1, before
        test='pub fn test_xcli_catalog_'+tests.split('pub fn test_xcli_catalog_')[case+1]
        result=run.replay(body.replace(before,after),test,True)
        assert result['failed']==1 and not result['passed']
        results.append(name)
        print('Refused',name,flush=True)
    return results
