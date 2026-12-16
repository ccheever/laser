"""Replay each observed host operation and all additional outcome fields."""


def step(i,x,trace,answer,literal,compact):
    shape,ticket,before,after,values,fail,wrong=x
    tag,verdict,payload,reason=shape
    body=['var state: FixedArray[u32,6]=fixed_new()',
          f'var ordinals: FixedArray[u32,{max(1,len(after))}]=fixed_new()']
    for name,row in (("before",before),("after",after)):
        body.append(f'var {name}: FixedArray[u64,{len(row)}]=fixed_new()')
        body.extend(f'{name}[{j}]={n}' for j,n in enumerate(row) if n)
    def call(phase):
        code=[0,7,tag,7,8,9][phase]
        if phase==wrong: code=0
        return (f'ses_cli_step(phase: {phase},tag: {code},verdict: {verdict if phase>=2 else 0},'
                f'reply: {str(ticket is not None).lower()},ok: {str(not fail or phase!=fail).lower()},'
                'before: before.as_slice(),after: after.as_slice(),edit state: state.as_mut_slice(),'
                'edit ordinals: ordinals.as_mut_slice())')
    out=answer[0]
    if len(answer)==2:
        terminal=6
    elif fail:
        terminal=10
    elif wrong:
        terminal=11 if out["message"].endswith("another kind") else 12
    elif "owner lease" in out["message"]:
        terminal=9
    elif out["message"].startswith("the input:"):
        terminal=7
    else:
        assert out["message"].startswith("the answer:")
        terminal=8
    for phase,action in zip([0]+trace,trace+[terminal]):
        body.append(f'if {call(phase)}!={action} or state[0]!={action}: return false')
    if terminal==6:
        code=22
        if "commit" in out:
            code={"CommitRefused":15,"ReplyRefused":21}[out["commit"]["verdict"]]
        positions=[values.index(w) for w in out["released"]]
        body.append(f'if state[2]!={code} or state[4]!={len(positions)}: return false')
        body.extend(f'if ordinals[{j}]!={pos}: return false' for j,pos in enumerate(positions))
        obj={k:out[k] for k in ("position","through","now_ms") if k in out}
        raw=compact(obj)
        n=len(raw)
        value=compact(payload) if tag in (1,2) else b''
        body.extend([f'var dst: FixedArray[u8,{n}]=fixed_new()',
                     f'var scratch: FixedArray[u8,{8+len((reason or "").encode())}]=fixed_new()'])
        def encode(limit):
            return (f'ses_cli_step_fields(kind: state[3],engine: {str(reason is not None).lower()},'
                    f'reason: {literal(reason or "")},value: {literal(value)},edit scratch: scratch.as_mut_slice(),'
                    f'edit dst: dst.as_mut_slice().take_mut({limit}))')
        body.extend([f'if {encode(n)}!={n}: return false',
                     f'if not dst.as_slice().eq_at(0,{literal(raw)}): return false',
                     f'if {encode(n-1)}!= -1: return false'])
    body.append('return true')
    return f'pub fn test_ses_cli_host_step_{i}() -> bool:\n\t'+'\n\t'.join(body)+'\n'
