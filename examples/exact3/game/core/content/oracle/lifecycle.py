def replay(lines):
    tests=[]
    for line in lines:
        op,*f=line.split()
        if op=='maker':
            n,v,d,h=f
            body=f'return gc_content_maker_case(n: {n}, byte: {v}, digest: {d}, hashed: {h})'
        elif op=='life':
            n,id,a,b,x,y,d,h,e,r=f
            body=f'return gc_content_life_case(n: {n}, id: {id}, a: {a}, b: {b}, first: {x}, last: {y}, decoded: {d}, hashed: {h}, encoded: {e}, resolutions: {r}, restore: false, duplicate: false)'
        elif op=='reuse':
            a,b,r,s=f
            args=f'n: 8, id: {id}, a: {a}, b: {b}, first: 17, last: 17, decoded: 0, hashed: 0, encoded: 0'
            body=f'return gc_content_life_case({args}, resolutions: {r}, restore: true, duplicate: false) and gc_content_life_case({args}, resolutions: {s}, restore: true, duplicate: true)'
        elif op=='gates':
            checks=[]
            for item in f:
                code=int(item[1:])
                if code==493:
                    checks.append('gc_content_codec(kind: 11, bytes: b"\\xff")==493')
                    continue
                args=[code!=496,code not in (495,497),code!=490,code!=491,code!=492,code!=497,code in (495,496)]
                params=', '.join(f'{name}: {str(value).lower()}' for name,value in zip('registered supplied source start found arguments edit_request'.split(),args))
                checks.append(f'gc_content_gate({params})=={code}')
            body='return '+' and '.join(checks)
        elif op=='resolver':
            d,x,a,y=f
            body=f'return gc_content_resolver_case(digest: {d}, actual: {a}, changed: {int(x[1:])}, refused: {int(y[1:])})'
        elif op=='budget':
            body=f'return gc_content_limit_case(limit: {f[0]})'
        else:
            continue
        tests.append(f'pub fn test_gc_content_{op}_{len(tests)}() -> bool:\n\t{body}\n')
    return tests
