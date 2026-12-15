from work import *
def save_vectors(data):
    rows=sorted(set(data.splitlines()))
    return '\n'.join(rows)+'\n'
def replay_rows():
    result=Path('oracle/replay.lsrk').read_text()
    cases=Path('oracle/rows.txt').read_text().splitlines()
    for start in range(0,len(cases),24):
        packed=bytearray()
        for case in cases[start:start+24]:
            for i,x in enumerate(map(int,case.split())):
                assert i<255
                if x:
                    n=(x.bit_length()+7)//8
                    packed.extend([i,n])
                    packed.extend(x.to_bytes(n,'little'))
            packed.append(255)
        raw=''.join('\\x%02x'%x for x in packed)
        result+=f'\npub fn test_la_obs_batch_{start}() -> bool:\n\tfacets fuel\n\treturn la_obs_vectors(b"{raw}")==0\n'
    return result
