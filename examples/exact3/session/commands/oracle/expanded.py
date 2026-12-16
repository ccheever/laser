def lit(s):
    return 'b"'+''.join(chr(x) if 32<=x<127 and x not in (34,92) else f"\\x{x:02x}" for x in s.encode())+'"'

def flag(x):
    return "true" if x else "false"

def write(call,text):
    size=len(text.encode())
    before=call.replace("buf.as_mut_slice()",f"buf.as_mut_slice().take_mut({size-1})")
    exact=call.replace("buf.as_mut_slice()",f"buf.as_mut_slice().take_mut({size})")
    rows=[f"var buf: FixedArray[u8,{max(1,size)}]=fixed_new()"]
    if size: rows.append(f"if {before}!= -1: return false")
    rows.append(f"if {exact}!={size}: return false")
    if size: rows.append(f"if not buf.as_slice().eq_at(0,{lit(text)}): return false")
    rows.append("return true")
    return rows

def project(op,a):
    dst="edit dst: buf.as_mut_slice()"
    if op=="loss":
        i,u,r,c,w,p,s,msg,lost=a
        for loss,text in [(False,msg),(True,lost)]:
            if loss and not msg: continue
            yield write(f'ses_cli_not_saved(index: {i},loss: {flag(loss)},has_reason: {flag(s is not None)},unsaved: {u},refused: {r},unconfirmed: {c},within: {w},replies: {p},reason: {lit(s or "")},{dst})',text)
    elif op=="settled":
        url,cp,count,items,expected=a
        rows=[f"var ids: FixedArray[u64,{max(len(items),1)}]=fixed_new()"]
        rows+=[f"ids[{i}]={n}" for i,n in enumerate(items)]
        yield rows+write(f"ses_cli_settled(url: {lit(url)},checkpoint: {lit(cp)},released: {count},cancelled: ids.as_slice().take({len(items)}),{dst})",expected)
    elif op=="reopen":
        url,cp,v,text=a
        yield write(f"ses_cli_reopen(url: {lit(url)},checkpoint: {lit(cp)},present: {flag(v is not None)},verified: {flag(v)},{dst})",text)
    else:
        mask,word,host,expected=a
        x,y,z,t,v=[flag(mask&(1<<i)) for i in range(5)]
        h=flag(host is not None)
        s=lit(word)
        args=dict(clock=f"word: {s}",ticket=f"word: {s}",scroll=f"to: {x},by: {y},px: {s}",
            wait=f"target: {s},named: {x},shows: {y},settled: {z},state: {t},presented: {v},hosted: {h}",
            answer=f"body: {x},failed: {y},status: {z},code: 599",
            set_token=f'step: {x},bounds: {y},hosted: {h},host: {lit(host or "")}',
            set_style=f"value: {x},remove: {y}",open=f"handle: {x},hosted: {h}",
            turns_recorded=f"named: {x},since: {y}",verify=f"handle: {x}")[op]
        rows=[f"let got=ses_cli_{op}({args})"]
        arg=op in ("clock","ticket","scroll","answer","wait")
        if isinstance(expected,str):
            tag="got.tag" if arg else "got"
            yield rows+write(f"ses_cli_error(tag: {tag},name: {s if mask&1 else lit(str())},{dst})",expected)
        elif arg:
            yield rows+[f"return got.tag=={expected[0]} and got.value=={expected[1]}"]
        else:
            yield rows+[f"return got=={expected[int(op=='verify')]}"]
