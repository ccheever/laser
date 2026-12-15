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


def schema_mutations(run,body,oracle):
    from schema_cases import inputs,outputs
    import json
    request=inputs(oracle)
    result=outputs(oracle)
    rows=list(map(json.loads,(oracle/'input.jsonl').read_text().splitlines()))
    limits=next(i for i,row in enumerate(rows) if 'maximum' in str(row))
    alternatives=list(map(json.loads,(oracle/'output.jsonl').read_text().splitlines()))
    refused=next(i for i,row in enumerate(alternatives) if len(row['properties']['result']['anyOf'])==3)
    changed=[
        ('draft','2020-12/schema','2020-10/schema',False,0),
        ('bounds','bits: xcli_p_wide(g:, i: arg.bounds+8)','bits: xcli_p_wide(g:, i: arg.bounds)',False,limits),
        ('verb title','b": output\\x22"','b": out\\x22"',True,0),
        ('refused result','if op.refused!=0:', 'if op.refused==0 and op.refused!=0:',True,refused),
        ('nested draft','op:, root: false, edit d:', 'op:, root: true, edit d:',True,0),
    ]
    results=[]
    for label,before,after,is_output,index in changed:
        prefix='pub fn test_xcli_'+('output_' if is_output else 'input_')
        parts=(result if is_output else request).split(prefix)
        test=parts[0]+prefix+parts[index+1]
        if label=='bounds':
            prefix='\t'*4+'xcli_p_decimal(edit d:, edit p:, '
            before,after='\n'+prefix+before,'\n'+prefix+after
        if label=='draft':
            before='b"\\x22$schema\\x22:\\x22https://json-schema.org/draft/'+before
            after=before.replace('2020-12','2020-10')
        assert body.count(before)==1,(label,before,body.count(before))
        assert run.replay(body.replace(before,after),test,True)['failed']==1
        results.append(label)
        print('Refused',label,flush=True)
    return results


def ops_mutations(run,body,oracle):
    from operations import operations
    prefix='pub fn test_xcli_ops_'
    split=operations(oracle).split(prefix)
    seeds=[
        ('selected op','if row==0: row=xcli_elem(data: g, list:, i:)', 'row=xcli_elem(data: g, list:, i:)',2),
        ('width','var width: u32=4','var width: u32=3',3),
        ('engine','s: b"engine")\n\t\t\tchars=6','s: b"engine")\n\t\t\tchars=5',0),
        ('row fields','kind: 4, edit d: dst','kind: 5, edit d: dst',1),
        ('budget','bits: xcli_p_wide(g:, i: budget+4)','bits: xcli_p_wide(g:, i: budget)',1),
        ('unknown op','if selected==0: return xcli_c_unknown','if selected!=0: return xcli_c_unknown',53),
    ]
    labels=[]
    for label,before,after,index in seeds:
        test=split[0]+prefix+split[index+1]
        assert body.count(before)==(2 if label=='selected op' else 1),(label,before,body.count(before))
        assert run.replay(body.replace(before,after),test,True)['failed']==1
        labels.append(label)
        print('Refused',label,flush=True)
    return labels
