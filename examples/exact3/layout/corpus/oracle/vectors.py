"""Encode recorded oracle calls as byte literals for all three K arms."""
import json
import lzma
from pathlib import Path
import struct


def raw(s):
    if isinstance(s,str): s=s.encode()
    return 'b"'+''.join('\\x%02x'%b for b in s)+'"'


def words(arr):
    return raw(struct.pack('<%di'%len(arr), *arr))


def stored(name):
    return lzma.decompress(Path('oracle/'+name+'.jsonl.xz').read_bytes())


def generate(group):
    tests=[]
    def add(call):
        tests.append(f'pub fn test_lc_{group}_{len(tests)}() -> bool:\n\tfacets fuel\n\treturn {call}\n')
    for tag,*vals in map(json.loads,stored('cases').splitlines()):
        if group=='scroll':
            if tag=='gutters':
                bits,d,(a,b),expected=vals
                add(f'lc_check_gutter(bits: {bits}, direction: {d}, a: {a}, b: {b}, expected: {words(expected)})')
            if tag=='measured':
                text,(a,b)=vals
                add(f'lc_check_measured(data: {raw(text)}, a: {a}, b: {b})')
            if tag=='overflow':
                e,p,answer=vals
                add(f'lc_scroll_hosts_overflows(extent: {e}, port: {p})=={str(answer).lower()}')
            if tag=='initial':
                current,policies,bars=vals
                add(f'lc_check_initial(current: {str(current).lower()}, data: {words(policies)}, expected: {words(bars)})')
        if group=='pages':
            if tag=='page':
                markup,before,expected=vals
                add(f'lc_check_page(markup: {raw(markup)}, before: {raw(before)}, expected: {raw(expected)})')
            if tag=='rows':
                data,rows=vals
                flat=[v for row in rows or [] for v in row]
                add(f'lc_check_rows(data: {raw(data)}, expected: {words(flat)}, valid: {str(rows is not None).lower()})')
        if group=='ranges':
            if tag=='range':
                i,t,name,current,cols,n,a,b,family,file=vals
                add(f'lc_check_range(id: {i}, set_id: {t}, current: {int(current)}==1, columns: {int(cols)}==1, length: {n}, start: {a}, end: {b}, name: {raw(name)}, file: {raw(file)}, family: {raw(bytes(family))})')
            if tag=='seeds':
                t,name,seeds=vals
                for pos in range(0,len(seeds),500):
                    add(f'lc_check_seeds(set_id: {t}, first: {pos}, name: {raw(name)}, seeds: {words(seeds[pos:pos+500])})')
            if tag=='unknown':
                add(f'lc_check_unknown(name: {raw(vals[0])}, msg: {raw(vals[1])})')
    if group=='scroll':
        rounds=list(map(json.loads,stored('rounds').splitlines()))
        for i in range(0,len(rounds),16):
            add(f'lc_check_rounds({words([x for r in rounds[i:i+16] for x in r])})')
        for line in dict.fromkeys(stored('policies').splitlines()):
            add(f'lc_check_policy({words(json.loads(line))})')
    return Path(f'oracle/{group}.lsrk').read_text()+'\n'+'\n'.join(tests)
