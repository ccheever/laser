from pathlib import Path

def literal(h):
    return 'b"'+("".join(f"\\x{v:02x}" for v in bytes.fromhex(h)) if h!="-" else "")+'"'

def render(oracle):
    cases=[]
    for row in (oracle/"cache-vectors").read_text().splitlines():
        op,*v=row.split()
        if op in ("seal","open"):
            key,src,*result=v
            ok=result[0] if op=="open" else 1
            expr=f"gv_workers_cache_case(seal: {int(op=='seal')}, ok: {ok}, key: {literal(key)}, source: {literal(src)}, expected: {literal(result[-1])})"
        elif op=="warm":
            loaded,created,hits,value=v
            expr=f"gv_cache_warm(loaded: {loaded}, created: {created}, hits: {hits})=={value}"
        elif op=="read":
            n,length,limit,expected,msg=v
            expr=f"gv_workers_read_case(size: {n}, reported: {length}, limit: {limit}, expected: {expected}, msg: {literal(msg)})"
        elif op=="driver":
            code,msg=v
            expr=f'gv_workers_check_message(issue: 7, full: 1, a: 0, b: 0, code: as_i32({int(code)&0xffffffff}), detail: b"", expected: {literal(msg)})'
        elif op=="save":
            n,limit,room,msg=v
            expr=f'gv_cache_room({limit})=={room} and gv_workers_check_message(issue: 6, full: 1, a: {n}, b: {limit}, code: 0, detail: b"", expected: {literal(msg)})'
        else: raise ValueError(op)
        cases.append(expr)
    blocks=[(oracle/"cache_tests.lsrk").read_text()]
    for i in range(0,len(cases),12):
        body="\n".join(f"\tif not ({expr}): return false" for expr in cases[i:i+12])
        blocks.append(f"pub fn test_gv_cache_{i}() -> bool:\n{body}\n\treturn true\n")
    return len(cases),"\n".join(blocks)
