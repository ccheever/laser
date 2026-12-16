from pathlib import Path

def change(body, module, before, after, count=1):
    source=(Path('catalog')/(module+'.lsrk')).read_text().rstrip()
    source='\n'.join(line for line in source.splitlines() if not line.startswith('from ')).strip()
    assert body.count(source)==1, module
    assert source.count(before)==count,(module,before,source.count(before))
    return body.replace(source,source.replace(before,after))


def mutations(body,tests):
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
    for name,before,after,case in seeds:
        module="version" if case<2 else "help"
        test='pub fn test_xcli_catalog_'+tests.split('pub fn test_xcli_catalog_')[case+1]
        yield name,change(body,module,before,after),test


def schema_mutations(body,oracle):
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
        module="output" if is_output and label!="verb title" else "input"
        yield label,change(body,module,before,after),test


def ops_mutations(body,oracle):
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
    for label,before,after,index in seeds:
        test=split[0]+prefix+split[index+1]
        count=2 if label=='selected op' else 1
        yield label,change(body,'operations',before,after,count),test


def explain_mutations(body,oracle):
    from explain import explanations
    prefix='pub fn test_xcli_explain_'
    split=explanations(oracle).split(prefix)
    seeds=[
        ('class width','chars: dg_len(class), width: 11','chars: dg_len(class), width: 10',0),
        ('file order','tree: input, edit tmp:','tree: repaired, edit tmp:',1),
        ('rule text','a: t[entry+12], edit d:','a: t[entry+10], edit d:',1),
        ('diagnostic text','raw:, repaired:, page: false','raw:, repaired:, page: true',1),
        ('unknown id','s: b"an id from the diagnostic table"','s: b"a diagnostic"',63),
        ('replace id','if i==at: xcli_p_s(edit d:, edit p:, s: name)','if i!=at: xcli_p_s(edit d:, edit p:, s: name)',62),
    ]
    for label,before,after,index in seeds:
        test=split[0]+prefix+split[index+1]
        yield label,change(body,'explain',before,after),test


def build_mutations(body,oracle):
    from tables import tables
    prefix='pub fn test_xcli_build_'
    split=tables(oracle).split(prefix)
    seeds=[
        ('optional Boolean defaults','if i==0: return 0\n\treturn e[i+8]', 'if i==0: return 1\n\treturn e[i+8]', 'minimum'),
        ('global requirement','if json and strict and help: return true','if strict and help: return true','need'),
        ('duplicate operation','stop: row, i: verb','stop: 0, i: verb','minimum'),
        ('integer interval','i: lo))<=as_i64','i: lo))>=as_i64','reverse'),
        ('schema object','b[as_u32(pair)]==123','b[as_u32(pair)]==91','array'),
        ('non unix','if not unix and e[h+7]>=20','if unix and e[h+7]>=20','other'),
        ('side effect','b"SideEffect::"','b"Effect::"','minimum'),
        ('argument bounds','b", range: Some(("','b", range: Some("','edges'),
    ]
    import json
    cases=[row[0] for row in json.loads((oracle/'tables.json').read_text())]
    for label,before,after,case in seeds:
        test=split[0]+prefix+split[cases.index(case)+1]
        yield label,change(body,'build',before,after),test


def revision_mutations(body,oracle):
    from metadata import metadata
    prefix='pub fn test_xcli_revision_'
    split=metadata(oracle).split(prefix)
    seeds=[
        ('windows stack','/STACK:8388608','/STACK:8388607',1),
        ('source revision','EXACT_SOURCE_REVISION','EXACT_REVISION',4),
        ('branch watch','if i==2 and branch==0: break','if i==2: break',3),
    ]
    for label,before,after,index in seeds:
        test=split[0]+prefix+split[index+1]
        yield label,change(body,'revision',before,after),test

def error_mutations(body,oracle):
    import json
    import refusals
    from tables import tables
    rows=[row[0] for row in json.loads((oracle/'tables.json').read_text())]
    prefix='pub fn test_xcli_build_'
    parts=tables(oracle).split(prefix)
    for name,before,after in [
        ('negative','tag==7 and kind==85','tag==7 and kind==84'),
        ('debug','else if c==0:', 'else if c==9:'),
        ('syntax','events:, full: true','events:, full: false'),
        ('extra row','unknown field ', 'missing field '),
        ('row missing','if not optional and (seen&bit)==0:', 'if optional and (seen&bit)==0:'),
        ('arg min','b"i64"', 'b"u64"'),
    ]:
        test=parts[0]+prefix+parts[rows.index(name)+1]
        yield name,change(body,'types',before,after),test
    for label,before,after in [
        ('table span','first: as_u32(span>>32)','first: 0'),
        ('table status','xcli_p_u(edit d: dst, edit p:, x: 1)','xcli_p_u(edit d: dst, edit p:, x: 0)'),
        ('table path','tables/operations.toml','tables/other.toml'),
    ]:
        yield label,change(body,'types',before,after),parts[0]+prefix+parts[rows.index('syntax')+1]
    prefix='pub fn test_xcli_catalog_invalid_'
    parts=refusals.replay(oracle).split(prefix)
    for name,before,after,i in [
        ('EOF span','if tag>19 and first!=0:', 'if first!=0:',0),
        ('schema label','the output of ', 'the output for ',0),
        ('line counting','line+=1','line+=2',40),
        ('JSON column','state[0]-start','state[0]-start+1',0),
        ('refusal prefix','the refused result of','the result of',1),
        ('collision name','shadows the record','shadows a record',-1),
    ]:
        test=parts[0]+prefix+parts[i+1 if i>=0 else i]
        yield name,change(body,'failures',before,after),test


def depth_mutations(body,oracle):
    from schema_cases import limits
    test='pub fn test_xcli_deep_'+limits(oracle).split('pub fn test_xcli_deep_')[2]
    for label,before,after in [
            ('definition payload','own.tail(at).take(as_u32(pair)-at)','own.tail(at).take(0)'),
            ('token loan','slots.len-p<3','slots.len-p<4'),
            ('reserved input','if start-key==8','if start-key==7')]:
        yield label,change(body,'output',before,after),test
    yield 'revision bytes',change(body,'revision','xcli_ce_lossy(s:,','xcli_ce_lossy(s: s.take(0),'),r'''pub fn test_xcli_git_text() -> bool:
	facets fuel
	var dst: FixedArray[u8, 5]=fixed_new()
	let n=xcli_git_text(s: b"a\xffb", edit dst: dst.as_mut_slice())
	return n==5 and dst.as_slice().eq_at(0,b"a\xef\xbf\xbdb")
'''
