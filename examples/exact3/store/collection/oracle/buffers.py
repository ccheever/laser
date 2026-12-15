"""Replay the two native owner traces against caller-backed K storage."""
import json
from pathlib import Path
import re


def source():
    point = Path('point.lsrk').read_text()
    price = point[point.index('fn col_oversize'):point.index('fn col_forget')]
    return '\n'.join((Path('vendor/api/store.lsrk').read_text(),
                      Path('types.lsrk').read_text(), price,
                      Path('buffers.lsrk').read_text()))


def tests(cases, literal):
    result = Path('oracle/empty.lsrk').read_text()
    for name in ['write', 'span']:
        trace = b''.join(bytes([len(row)]) + row for row in cases[name])
        template = Path('oracle/loan_'+name+'s.lsrk').read_text()
        result += template.replace('TRACE', literal(trace)).replace('COUNT', str(len(cases[name])))
    return result + Path('oracle/loan_limits.lsrk').read_text()


def verify(laser, run, s, lean):
    path = s/'buffers.lsrk'
    path.write_text(source())
    run(laser, 'build', path, '--target=wasm32', '--release', '--lean', '-o', s/'buffers.wasm')
    for target in ['native64', 'wasm32']:
        data = json.loads(run(laser, 'verify', path, '--lean', '--target='+target, '--json'))
        assert data['ok'] and data['lean_certify_ok'] and data['verification_mode']=='lean4'
        a = data['lean_approved_sites']
        lean['buffers_'+target] = dict(approved=a, residual=data['lean_total_sites']-a, functions=data['total_fns'])


def check(laser, run, s, cases, literal):
    path = s/'buffer_test.lsrk'
    src, test = source(), tests(cases, literal)
    path.write_text(src+test)
    parity = run(laser, 'test', path, '--target=native64', log='buffers.log')
    count = int(re.search(r'(\d+)/\d+ passed',parity)[1])
    run(laser, 'build', path, '--target=wasm32', '--release', '--lean', '-o', s/'buffer_test.wasm')
    wasm = int(run('node','oracle/wasm.js','buffer_test.wasm'))
    assert count == wasm and count == len(re.findall('pub fn test_col_', test))
    faults = [
        ('not adjacent and end==0', 'not adjacent and end==1'),
        ('h[at+1],key: lo)<=0','h[at+1],key: lo)<0'),
        ('h[at+1],key: hi)<0','h[at+1],key: hi)<=0'),
        ('h[1]==(h.len-2)/3: return 1','h[1]>(h.len-2)/3: return 1'),
        ('if need>as_u64(data.len): return 2','if need>=as_u64(data.len): return 2'),
        ('if need>as_u64(data.len): return 3','if need>=as_u64(data.len): return 3'),
        ('if h[1]==(h.len-2)/5: return 3','if h[1]==(h.len-2)/5: return 2'),
        ('h[at+3+i]=h[tail+i]', 'h[at+3+i]=h[tail]'),
        ('if op==10: actual=price.packet', 'if op==9: actual=price.packet'),
        ('price.submitted+=arg', 'price.submitted+=arg+1'),
        ('if price.probe and arg>limit', 'if price.probe and arg>=limit'),
        ('if state.len<8 or', 'if state.len<=8 or'),
        ('pair[0]=item.key+4','pair[0]=item.key+5'),
        ('h[at+4]=as_u32(deleted)', 'h[at+4]=as_u32(not deleted)'),
        ('h[j]=h[j+5]', 'h[j]=h[j+4]'),
        ('price.packet+=8+bytes', 'price.packet+=7+bytes'),
        ('collapse: op>=4', 'collapse: op>4'),
        ('if arg>18446744073709551615-price.submitted: return 4',
         'if arg>18446744073709551615-price.submitted: return 3'),
    ]
    changed = s/'buffer_mutant.lsrk'
    faults.append(('while l<r:', 'while l<=r:'))
    for i,(a,b) in enumerate(faults):
        assert src.count(a)==1, a
        predicates = Path('oracle/empty.lsrk').read_text() if a=='while l<r:' else test
        changed.write_text(src.replace(a,b)+predicates)
        run(laser,'test',changed,'--target=native64',log=f'buffer{i}.log',mutant=True)
    return dict(three_arm_tests=count, wasm_tests=wasm, mutations=len(faults),
                repeated_vectors=len(cases['write'])+len(cases['span']))
