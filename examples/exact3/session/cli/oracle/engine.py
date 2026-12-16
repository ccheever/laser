"""Render observed Client requests and the original settle result."""
from pathlib import Path


def engine(i,x,trace,answer,literal,compact):
    start,delivery,turns,log,all_work,values,fail=x
    table=[]
    releases=[]
    cancels=[]
    for index,code,delivered,tickets,cancelled,url in turns:
        releases.extend(tickets)
        cancels.extend(cancelled)
        table.extend([index,code,int(delivered is not None),delivered or 0,len(releases),len(cancels)])
    body=['var job: FixedArray[u64,8]=fixed_new()',
          f'var kept: FixedArray[u32,{max(1,len(all_work))}]=fixed_new()']
    args=[]
    for name,row in (("turns",table),("released",releases),("cancelled",cancels),
                     ("records",[p[0] for p in log]),("current",all_work)):
        body.append(f'var {name}: FixedArray[u64,{max(1,len(row))}]=fixed_new()')
        body.extend(f'{name}[{j}]={n}' for j,n in enumerate(row) if n)
        args.append(f'{name}: {name}.as_slice().take({len(row)})')
    def call(step):
        return (f'ses_cli_settle(step: {step},ok: {str(step==0 or step!=fail).lower()},'
                f'start: {start},given: {str(delivery is not None).lower()},ticket: {delivery or 0},'
                +','.join(args)+',edit job: job.as_mut_slice(),edit kept: kept.as_mut_slice())')
    terminal=6 if fail else (4 if len(answer)==2 else 5)
    for step,action in zip([0]+trace,trace+[terminal]):
        body.append(f'if {call(step)}!={action} or job[0]!={action}: return false')
        if step==0:
            body.append(f'if job[1]!={start}: return false')
    if terminal==4:
        expected=answer[0]
        positions=[values.index(w) for w in expected["released"]]
        body.append(f'if job[5]!={len(positions)} or job[7]!={len(expected["cancelled"])}: return false')
        for j,k in enumerate(positions):
            body.append(f'if kept[{j}]!={k}: return false')
        assert expected["cancelled"]==cancels
        if turns:
            assert expected["url"]==turns[-1][-1]
        else:
            assert expected["url"]==""
        body.append(f'if job[4]!={len(turns)}: return false')
    if terminal==5:
        msg=answer[0]["message"]
        reason,verdict=msg.rsplit(": the engine answered ",1)
        ordinal=next(k for k,t in enumerate(turns) if reason.split(" ",2)[1]==str(t[0]))
        index=turns[ordinal][0]
        record=max([j+1 for j,r in enumerate(log) if r[0]==index],default=0)
        commit=compact(log[record-1][1]) if record else b""
        n=len(reason.encode())
        body.extend([f'if job[4]!={ordinal+1} or job[5]!={record}: return false',
            f'var dst: FixedArray[u8,{n}]=fixed_new()',
            f'if ses_cli_turn_refusal(index: {index},commit: {literal(commit)},edit dst: dst.as_mut_slice())!={n}: return false',
            f'if not dst.as_slice().eq_at(0,{literal(reason)}): return false',
            f'if ses_cli_turn_refusal(index: {index},commit: {literal(commit)},edit dst: dst.as_mut_slice().take_mut({n-1}))!= -1: return false'])
    body.append(f'return {call(terminal)}== -2')
    return f'pub fn test_ses_cli_engine_{i}() -> bool:\n\t'+'\n\t'.join(body)+'\n'
