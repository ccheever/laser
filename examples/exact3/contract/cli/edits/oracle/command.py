import json

def tests(answers,lit):
    result=['from "migrate.lsrk" import cli_migrate_run, cli_edits_room']
    for i,(row,) in enumerate(answers('migrate',('serde_json',))):
        args,before,after,errors,io,stdout,stderr,code=json.loads(row)
        arg=args[0] if args else ''
        result.extend([f'pub fn test_cli_command_{i}() -> bool:', '  var state: FixedArray[u32,7]=fixed_new()', '  var dst: FixedArray[u8,2048]=fixed_new()'])
        seq=0
        def turn(op,ok=True,text='',want='',stream=0,compare=False):
            nonlocal seq
            a,b=(before,after) if compare else ('','')
            msg=want.encode()
            result.append(f'  if cli_migrate_run(argc: {len(args)}, arg: {lit(arg.encode())}, session: 71, generation: 3, sequence: {seq}, ok: {str(ok).lower()}, before: {lit(a.encode())}, after: {lit(b.encode())}, detail: {lit(text.encode())}, errors: {len(errors)}, edit state: state.as_mut_slice(), edit dst: dst.as_mut_slice())!={len(msg)}: return false')
            seq+=1
            result.append(f'  if state[0]!=71 or state[1]!=3 or state[2]!={seq} or state[3]!={op} or state[5]!={stream}: return false')
            if msg: result.append(f'  if not dst.as_slice().eq_at(0,{lit(msg)}): return false')
        if stdout.startswith('usage') or stderr.startswith('usage'):
            turn(0,want=stdout or stderr,stream=1 if stdout else 2)
        else:
            turn(23)
            if before is None:
                turn(0,False,io,stderr,2)
            else:
                turn(24)
                if errors:
                    turn(26,False)
                    lines=stderr.splitlines(keepends=True)
                    assert len(lines)==len(errors)
                    for j,(error,line) in enumerate(zip(errors,lines)):
                        result.append(f'  if state[6]!={j}: return false')
                        turn(26 if j+1<len(errors) else 0,True,error,line,2)
                elif before==after:
                    turn(0,want=stdout,stream=1,compare=True)
                else:
                    turn(25,compare=True)
                    turn(0,want=stdout,stream=1)
        result.append(f'  return state[4]=={code}')
    result.append((__import__('pathlib').Path(__file__).parent/'command.in').read_text())
    return result
