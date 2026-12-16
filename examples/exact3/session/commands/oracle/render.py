"""Use only the captured Diagnostic fields to build each expected image."""
import json
from pathlib import Path


def literal(s):
    if isinstance(s,str):
        s=s.encode()
    return 'b"'+''.join(chr(x) if 32<=x<=126 and x not in (34,92) else f'\\x{x:02x}' for x in s)+'"'


def image(findings):
    rows=[]
    dst=bytearray()
    for d in findings:
        assert all(d[k] is None for k in ("actual","expected","range","host_fact"))
        assert d["consequences"]==d["related"]==[]
        assert d["class"]=="finding"
        title=""
        argv=b""
        if d["fixes"]:
            fix,=d["fixes"]
            assert fix["action"]["kind"]=="command" and fix["applicability"]=="none"
            title=fix["title"]
            for arg in fix["action"]["argv"]:
                b=arg.encode()
                argv+=len(b).to_bytes(4,"little")+b
        rows.extend([1,{"error":1,"warning":2}[d["severity"]],3])
        for arg in (d["id"],d["message"],d["lost"],d["doc"],title,argv):
            dst.extend(arg if isinstance(arg,bytes) else arg.encode())
            rows.append(len(dst))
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
    lines=Path("oracle/vectors.jsonl").read_text().rstrip("\n").split("\n")
    return Path("oracle/private.lsrk").read_text()+"\n"+"\n".join(
        capture(i,*json.loads(line)) for i,line in enumerate(lines))
