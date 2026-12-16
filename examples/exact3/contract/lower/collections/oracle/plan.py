"""Keep Plan's private records in the same sibling as the builder's."""

def stage(lower, work):
    source=(lower/'vendor/plan/shared/plan.lsrk').read_text()
    # The published wrapper discards the six development counters. The
    # hosted work tests need the actual counters from the same encode.
    # Preserve the signature and the production call, exposing its work
    # alongside the two counters in the caller's existing work arena.
    start=source.index('pub fn plan_collection_save_account(')
    scope=source[start:source.index('\n\n',start)]
    assert scope.count('edit frame_work: none.as_mut_slice().take_mut(0)')==1
    instrumented=scope.replace('FixedArray[u64,1]', 'FixedArray[u64,6]').replace(
        'return plan_collection_plan_from_plan_account(', 'let result=plan_collection_plan_from_plan_account('
    ).replace('none.as_mut_slice().take_mut(0)', 'none.as_mut_slice()')
    instrumented+='''
\tif work.len==8:
\t\tfor i in 0..<6: work[2+i]=none[i]
\treturn result'''
    (work/'plan.lsrk').write_text(source.replace(scope,instrumented))


def cases(raw,lit):
    import json
    lines=[]
    for i,record in enumerate(raw.splitlines()):
        meta,source,ends,writes,data,want,projected,descending,refusal=json.loads(record)
        assert meta[0]==i
        lines.extend([f'pub fn test_cl_col_envelope_{i}() -> bool:', '  facets fuel'])
        for key,words in [('m',meta),('a',ends),('w',writes)]:
            lines.append(f'  var {key}: FixedArray[u32,{max(1,len(words))}]=fixed_new()')
            lines.extend(f'  {key}[{j}]={n}' for j,n in enumerate(words) if n)
        lines.extend(['  let source='+lit(bytes(source)),
                      '  let data='+lit(bytes(data)), '  let want='+lit(bytes(want)),
                      '  var body: FixedArray[u8,2500]=fixed_new()',
                      '  var scratch: FixedArray[u32,1024]=fixed_new()',
                      '  var map: FixedArray[u64,1024]=fixed_new()',
                      '  var dst: FixedArray[u8,2500]=fixed_new()',
                      '  var receipt: FixedArray[u64,12]=fixed_new()'])
        def invoke(body='data.len',scratch='1024',table='1024',out='want.len',header='15',end='a.as_slice().len',src='source',sites=None,answer='12',input='data'):
            if sites is None: sites=f'w.as_slice().take({len(writes)})'
            return f'cl_col_job_save(meta: m.as_slice().take({header}), source: {src}, ends: a.as_slice().take({end}), writes: {sites}, data: {input}, edit body: body.as_mut_slice().take_mut({body}), edit scratch: scratch.as_mut_slice().take_mut({scratch}), edit map: map.as_mut_slice().take_mut({table}), edit receipt: receipt.as_mut_slice().take_mut({answer}), edit dst: dst.as_mut_slice().take_mut({out}))'
        lines.extend([f'  if {invoke()}!=1: return false',
                      '  if receipt[0]!=as_u64(want.len) or not dst.as_slice().eq_at(0,want): return false',
                      f'  if receipt[1]!={0 if i==2 else 4294967295} or receipt[2]!={projected} or receipt[3]!={int(descending)}: return false',
                      f'  if receipt[4]!={0 if i==1 else 4294967295} or receipt[5]!=0 or receipt[7]!=1: return false',
                      f'  if receipt[6]!={len(writes)}: return false'])
        if i==0:
            for args,status in [({'body':'0'},3),({'scratch':'0'},4),({'table':'0'},5),({'out':'want.len-1'},6),({'answer':'11'},0),({'header':'14'},0),({'end':'3'},0),({'sites':'w.as_slice().take(1)'},0),({'src':'source.take(2)'},0),({'input':'b""'},2)]:
                lines.append(f'  if {invoke(**args)}!={status}: return false')
            for name,value,original in [('m[0]',3,0),('m[3]',256,0),('m[14]',2,0),('m[12]',3,2),('m[11]',0,4294967295),('w[2]',4,writes[2]),('a[1]',0,ends[1]),('m[12]',1,2)]:
                lines.extend([f'  {name}={value}',f'  if {invoke()}!=0: return false',f'  {name}={original}'])
            lines.extend(['  m[12]=0',f'  if {invoke(end="4",body="0")}!=3: return false',
                          '  m[12]=2',
                          '  let empty=PlanText(offset: 0, len: 0, lent: true)',
                          '  let code=PlanCodeError(tag: 0, pc: 0, name: 0, value: 0)',
                          '  let err=PlanError(tag: 36, table: 0, row: 0, field: 0, x: 0, y: 0, code:)',
                          '  let failure=PlanRefusal(reason: 0, source: empty, error: err)',
                          '  let e=PlanCollectionError(tag: 1, name: empty, refusal: failure)',
                          '  if cl_col_plan_error(e:, source:, data:, edit receipt: receipt.as_mut_slice(), edit dst: dst.as_mut_slice())!=0: return false'])
        lines.extend(['  m[6]=0','  m[5]=0',f'  if {invoke()}!=2: return false',
                      f'  if receipt[0]!={len(refusal.encode())} or not dst.as_slice().eq_at(0,{lit(refusal)}): return false'])
        lines.append('  return true\n')
    assert i==2
    return '\n'.join(lines)
