"""Use only the captured Diagnostic fields to build each expected image."""
import json
from pathlib import Path


def literal(s):
    if isinstance(s,str):
        s=s.encode()
    return 'b"'+''.join(chr(x) if 32<=x<=126 and x not in (34,92) else f'\\x{x:02x}' for x in s)+'"'


def image(findings,extended=False):
    rows=[]
    dst=bytearray()
    for d in findings:
        if not extended: assert all(d[k] is None for k in ("actual","expected","range","host_fact"))
        assert d["consequences"]==d["related"]==[]
        assert d["range"] is None
        applicability=3
        title=""
        argv=b""
        if d["fixes"]:
            fix,=d["fixes"]
            assert fix["action"]["kind"]=="command"
            applicability={"machine-applicable":1,"possibly-wrong":2,"none":3}[fix["applicability"]]
            title=fix["title"]
            for arg in fix["action"]["argv"]:
                b=arg.encode()
                argv+=len(b).to_bytes(4,"little")+b
        rows.extend([{"finding":1,"usage":2,"environment":3,"internal":4}[d["class"]],{"error":1,"warning":2}[d["severity"]],applicability])
        for arg in (d["id"],d["message"],d["lost"],d["doc"],title,argv):
            dst.extend(arg if isinstance(arg,bytes) else arg.encode())
            rows.append(len(dst))
        if extended:
            flags=0
            fact=d["host_fact"] or {}
            for i,arg in enumerate([d["expected"],d["actual"],fact.get("host"),fact.get("fact")]):
                if arg is not None:
                    flags|=1<<i
                    dst.extend(arg.encode())
                rows.append(len(dst))
            rows.append(flags)
    return rows,dst


def capture(i,x,findings):
    words,text=image(findings)
    summary='\n'.join(d["message"] for d in findings if d["severity"]=="error").encode()
    args=("unsaved: {unsaved}, refused: {refused}, unconfirmed: {unconfirmed}, wait: {within_ms}").format(**x)
    whole=f'ses_cli_not_saved({args}, replies: {x.get("unstored_replies",0)}, closed: {str("store_close" in x).lower()}, why: {literal(x.get("store_close",""))}'
    def call(rows,size):
        return f'{whole}, edit rows: rows.as_mut_slice().take_mut({rows}), edit dst: dst.as_mut_slice().take_mut({size}))'
    def messages(size):
        return f'ses_cli_edits_not_saved({args}, edit dst: dst.as_mut_slice().take_mut({size}))'
    n=len(text)
    m=len(words)
    body=[f'var rows: FixedArray[u32,{m+1}]=fixed_new()',f'var dst: FixedArray[u8,{n+1}]=fixed_new()',
          f'if {call(m,n)}!={(len(findings)<<32)+n}: return false']
    if n:
        raw=b''.join(word.to_bytes(4,"little") for word in words)
        body.extend([f'if not dst.as_slice().eq_at(0,{literal(text)}): return false',
                     f'if not ses_cli_words(rows: rows.as_slice().take({m}), raw: {literal(raw)}): return false',
                     f'if {call(m-1,n)}!= -1: return false',
                     f'if {call(m,n-1)}!= -1: return false'])
    body.append(f'if {messages(len(summary))}!={len(summary)}: return false')
    if summary:
        body.append(f'if not dst.as_slice().eq_at(0,{literal(summary)}): return false')
        body.append(f'if {messages(len(summary)-1)}!= -1: return false')
    body.append("return true")
    return f'pub fn test_ses_cli_close_{i}() -> bool:\n\t'+'\n\t'.join(body)+'\n'


def replay():
    engine=__import__("runpy").run_path("oracle/engine.py")["engine"]
    step=__import__("runpy").run_path("oracle/step.py")["step"]
    def host(i,x,seen,answer):
        return step(i,x,seen,answer,literal,compact)
    def trace(i,x,seen,answer):
        return engine(i,x,seen,answer,literal,compact)
    parts=[Path("oracle/private.lsrk").read_text()]
    for path,render in [("vectors",capture),("clock",clock),("settlement",settlement),("refusal",refusal),("engine",trace),("step",host)]:
        rows=Path("oracle",path+".jsonl").read_text().rstrip("\n").split("\n")
        parts.extend(render(i,*json.loads(line)) for i,line in enumerate(rows))
    return "\n".join(parts)


def clock(i,kind,x,answer):
    body=[]
    if kind=="clock":
        body.append(f'return ses_cli_clock(word: {literal(x or "")})== {answer}')
    else:
        assert kind=="time"
        body.append(f'var ms: FixedArray[u64,{max(1,len(x))}]=fixed_new()')
        body.append('var result: FixedArray[u64,1]=fixed_new()')
        for k,(_,_,bits) in enumerate(x):
            body.append(f'ms[{k}]={bits}')
        code=literal(bytes(t[0] for t in x))
        passed=literal(bytes(t[1] for t in x))
        body.append(f'if not ses_cli_clock_time(cause: {code},accepted: {passed},ms: ms.as_slice().take({len(x)}),edit result: result.as_mut_slice()): return false')
        body.append(f'return result[0]=={answer}')
    return f'pub fn test_ses_cli_clock_{i}() -> bool:\n\t'+'\n\t'.join(body)+'\n'


def compact(value):
    return json.dumps(value,ensure_ascii=False,separators=(",",":"),sort_keys=True).encode()


def settlement(i,kind,x,value,text=None):
    raw=compact(value)
    n=len(raw)
    body=[f'var dst: FixedArray[u8,{n}]=fixed_new()']
    if kind=="work":
        ticket,target,method,url,forced,source=x
        args=(f'ticket: {ticket},target: {literal(target)},method: {literal(method)},url: {literal(url)},'
              f'forced: {str(forced).lower()},body: {literal(bytes(source))}')
        m=len(value["body"].encode())
        def release(space,room):
            return f'ses_cli_released({args},edit scratch: scratch.as_mut_slice().take_mut({space}),edit dst: dst.as_mut_slice().take_mut({room}))'
        body.extend([f'var scratch: FixedArray[u8,{max(1,m)}]=fixed_new()',
                     f'if {release(m,n)}!={n}: return false',
                     f'if not dst.as_slice().eq_at(0,{literal(raw)}): return false',
                     f'if {release(m,n-1)}!= -1: return false'])
        if m:
            body.append(f'if {release(m-1,n)}!= -1: return false')
    else:
        assert kind=="settled"
        checkpoint,url,values,cancelled,verdict,why=x
        m=len(text.encode())
        body.extend([f'var text: FixedArray[u8,{m}]=fixed_new()','var sizes: FixedArray[u32,2]=fixed_new()',
                     f'var ends: FixedArray[u32,{max(1,len(values))}]=fixed_new()',
                     f'var cancel: FixedArray[u64,{max(1,len(cancelled))}]=fixed_new()'])
        packed=b""
        for index,obj in enumerate(values):
            packed+=compact(obj)
            body.append(f'ends[{index}]={len(packed)}')
        for index,ticket in enumerate(cancelled):
            body.append(f'cancel[{index}]={ticket}')
        args=(f'checkpoint: {literal(checkpoint)},url: {literal(url)},work: {literal(packed)},'
              f'ends: ends.as_slice().take({len(values)}),cancelled: cancel.as_slice().take({len(cancelled)}),'
              f'verdict: {verdict},named: {str(why is not None).lower()},cause: {literal(why or "")}')
        def settled(room,cap):
            return (f'ses_cli_settled_at({args},edit dst: dst.as_mut_slice().take_mut({room}),'
                    f'edit text: text.as_mut_slice().take_mut({cap}),edit sizes: sizes.as_mut_slice())')
        body.extend([f'if {settled(n,m)}!=0: return false',
                     f'if sizes[0]!={n} or sizes[1]!={m}: return false',
                     f'if not dst.as_slice().eq_at(0,{literal(raw)}): return false',
                     f'if not text.as_slice().eq_at(0,{literal(text)}): return false',
                     'sizes[0]=42','sizes[1]=7',
                     f'if {settled(n-1,m)}!= -1: return false',
                     f'if {settled(n,m-1)}!= -1: return false',
                     'if sizes[0]!=42 or sizes[1]!=7: return false'])
    body.append("return true")
    return f'pub fn test_ses_cli_{kind}_{i}() -> bool:\n\t'+'\n\t'.join(body)+'\n'


def refusal(i,x,d):
    kind,number,detail,host=x
    rows,text=image([d],True)
    raw=b''.join(word.to_bytes(4,"little") for word in rows)
    n=len(text)
    args=(f'kind: {kind},number: {number},detail: {literal(detail)},named: {str(host is not None).lower()},'
          f'host: {literal(host or "")},edit words: rows.as_mut_slice()')
    return f'''pub fn test_ses_cli_refusal_{i}() -> bool:
	var rows: FixedArray[u32,14]=fixed_new()
	var dst: FixedArray[u8,{n}]=fixed_new()
	if ses_cli_refused({args},edit dst: dst.as_mut_slice())!={n}: return false
	if not dst.as_slice().eq_at(0,{literal(text)}): return false
	if not ses_cli_words(rows: rows.as_slice(),raw: {literal(raw)}): return false
	rows[0]=77
	if ses_cli_refused({args},edit dst: dst.as_mut_slice().take_mut({n-1}))!= -1: return false
	return rows[0]==77
'''
