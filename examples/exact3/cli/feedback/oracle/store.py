from replay import lit

def replay():
    tests='''
fn xf_store_test(kind: u32,fault: u32,trace: Slice[u8],want: u32) -> bool:
    var state: FixedArray[u32,4]=fixed_new()
    var op=xcli_store(kind:,op: 0,ok: false,edit state: state.as_mut_slice())
    if state[2]!=kind+4 or state[3]!=kind+7: return false
    for i in 0..<trace.len:
        if op!=as_u32(trace[i]): return false
        op=xcli_store(kind:,op:,ok: op!=fault,edit state: state.as_mut_slice())
    return op==want
fn xf_path_test(id: u32,name: Slice[u8]) -> bool:
    var d: FixedArray[u8,16]=fixed_new()
    let n=xcli_store_name(id:,edit d: d.as_mut_slice())
    return n==as_i64(name.len) and d.as_slice().eq_at(0,name)
pub fn test_xcli_clock() -> bool:
    return xcli_epoch(valid: true,seconds: 18446744073709551615)==18446744073709551615 and xcli_epoch(valid: false,seconds: 9)==0
pub fn test_xcli_detail() -> bool:
    if not xcli_no_detail(bits: 0): return false
    for i in 1..<16:
        if xcli_no_detail(bits: i): return false
    return true
'''.replace('    ','\t')
    for i,name in enumerate(['.exact3','feedback','sessions','active-session','meta.json','.telemetry.lock','.notes.lock','.acks.lock','telemetry.jsonl','notes.jsonl','acks.jsonl','telemetry.seq']):
        tests+=f'pub fn test_xcli_store_path_{i}() -> bool:\n\treturn xf_path_test(id: {i},name: {lit(name)})\n'
    traces=[(1,0,[1,2,3,4,5],10),(1,4,[1,2,3,4],11),(1,5,[1,2,3,4,5],11),
            (2,0,[6,7,8],10),(2,8,[6,7,8],11),(3,0,[9],10),(3,9,[9],11)]
    for i,(kind,step,ops,want) in enumerate(traces):
        tests+=f'pub fn test_xcli_store_step_{i}() -> bool:\n\treturn xf_store_test(kind: {kind},fault: {step},trace: {lit(bytes(ops))},want: {want})\n'
    return tests

def mutations(run,batch,body,tests):
    seeds=[
        ('time','if valid: return seconds','if not valid: return seconds','clock'),
        ('absent','bits&15','bits&7','detail'),
        ('lock','state[2]=kind+4','state[2]=kind+3','store_step_0'),
        ('order','else if op!=4: next=10','else if op==4: next=10','store_step_0'),
        ('sequence','if not ok: next=11','if ok: next=11','store_step_1'),
        ('note path','b"notes.jsonl"','b"acks.jsonl"','store_path_9'),
        ('ack','if kind==3: state[0]=9','if kind==3: state[0]=8','store_step_6'),
    ]
    return batch.refuse(run,body,tests,['store'],seeds,4,'feedback')
