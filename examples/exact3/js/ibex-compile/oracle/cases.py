from pathlib import Path

def lit(h):
    return 'b"' + ''.join('\\x%02x'%b for b in bytes.fromhex(h)) + '"'

def cases():
    vectors=Path("oracle/vectors.tsv").read_text()
    code='\n'+Path('oracle/replay.lsrk').read_text()
    for i,line in enumerate(vectors.splitlines()):
        op,*args=line.split('\t')
        if op=='limit':
            call=f'jic_package_max_functions()=={args[0]}'
        else:
            *v,tag,h=args
            end=f'tag:{tag},expected:{lit(h)})'
            if op=='check':
                call=f'jic_case(s:{lit(v[0])},'+end
            elif op=='admit':
                s,a,b,loc=v
                call=f'jic_admit_case(s:{lit(s)},a:{a},b:{b},locals:{lit(loc)},'+end
            elif op=='bundle':
                p,a,b=v
                call=f'jic_bundle_case(present:{p}==1,a:{a},b:{b},'+end
            elif op=='missing':
                call=f'jic_graph_case(spec:{lit(v[0])},names:b"",index:JA_BAD,expected:{lit(h)})'
            elif op=='graph':
                # Recover the selected row from the complete independent single-module result.
                sources=[b'',b'export const x = 1;',b'export const x = 2;']
                idx,=[j for j,s in enumerate(sources) if f"module\t612e6a73\t{s.hex()}\t2\t{h}\n" in vectors]
                call=f'jic_graph_case(spec:b"a.js",names:{lit(v[0])},index:{idx},expected:b"")'
            elif op=='module':
                name,s=v
                ts=int(bytes.fromhex(name).endswith((b'.ts',b'.tsx',b'.mts')))
                payload=bytes.fromhex(h)
                if tag=='7':
                    prefix=b'ibex-compile failed for '+bytes.fromhex(name)+b': '
                    assert payload.startswith(prefix)
                    payload=payload[len(prefix):]
                call=f'jic_module_case(name:{lit(name)},s:{lit(s)},ts:{ts},tag:{tag},backend:{lit(payload.hex())},expected:{lit(h)})'
            else:
                raise ValueError(op)
        code+=f'\nfn test_{op}_{i}() -> bool:\n  return {call}\n'
    return code
