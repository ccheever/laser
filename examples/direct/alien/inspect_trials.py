"""Inspect the linked treatments and challenge invalid provider widths off the clock."""
from pathlib import Path
import re
import subprocess as sp
import sys

if not __debug__:
    raise RuntimeError('Use Python with assertions enabled')


def body(exe,symbol):
    listing=sp.check_output(['llvm-objdump','-d','--disassemble-symbols=_'+symbol,exe],text=True)
    lines=re.findall(r'^([0-9a-f]+): ([0-9a-f]{8})\s+(.+)$',listing,re.M)
    assert lines
    print(symbol,lines[0][0],len(lines)*4,lines[0][-1],sum('[sp' in row for a,w,row in lines))
    # With reversed order these two copies straddle a page boundary.
    # Compare ADRP register and resolved page, not the relative encoding.
    return [row.split('<')[0].strip() if row.startswith('adrp') else w
            for a,w,row in lines],listing


def widths(d):
    # Standalone negative control on the checked, emitted consumer. Use
    # a known successful four-byte opcode twice. Only the second result
    # is corrupted, before the consumer handles its status.
    src=(d/'copied/cache_use.c').read_text()
    line='l_6 = l_5;'
    assert src.count(line)==1
    src=src.replace(line,line+'\n        if (l_3 == 4u) l_6.width = fault;')
    src='static unsigned char fault;\n'+src+"""
int main(void) {
    uint8_t code[]={129,0,0,0,129,0,0,0};
    CacheUse answer;
    for (int i=0; i<2; ++i) {
        fault=i ? 5 : 0;
        if (copied_cache_use((LaserSliceU8){code,8}, &answer) != LASER_OK ||
            answer.pc!=4 || answer.wire!=129 || answer.distinct || answer.status!=5) return 1;
    }
    return 0;
}
"""
    exe=d/'width-probe'
    sp.run(['clang','-std=c11','-O3','-I',d/'copied','-x','c','-','-o',exe],
           input=src,text=True,check=True)
    sp.run([exe],check=True)


def rust_calls(exe):
    # The driver imports the standalone solver through the control crate.
    # That call is distinct from the untouched shipping liveness function.
    listing=sp.check_output(['llvm-objdump','-d','--no-show-raw-insn','--demangle',exe],text=True)
    caller=None
    calls=[]
    for line in listing.splitlines():
        if line.endswith('>:'):
            caller=line.partition('<')[2][:-2]
        if line.endswith('::outside>') and re.search(r'\bbl\s+',line):
            calls.append((caller,line.partition('<')[2][:-1]))
    print(exe.name,calls)
    assert sorted(calls)==[
        ('control::analyze::flow::solve::<false, true>', 'control::analyze::flow::outside'),
        ('flat::analyze::compute_liveness', 'flat::analyze::flow::outside')]


def check(work):
    rust_calls(work/'edge/memory')
    placements=[]
    for order in ('normal','reverse'):
        edge=work/'edge'/order
        d=work/'decode'/order
        symbols=sp.check_output(['nm','-n',edge],text=True)
        positions=[m for m in re.findall(r' T _(\w+)_solve$',symbols,re.M)
                   if m in ('plain','carry','portable','exact')]
        assert len(positions)==4
        placements.append(positions)
        helpers=[s.split()[-1] for s in symbols.splitlines() if s.endswith('_right_row')]
        assert helpers==['_plain_right_row']
        rust_calls(edge)
        _,callee=body(edge,'plain_right_row')
        _,outline=body(edge,'plain_solve')
        plain,ordinary=body(edge,'carry_solve')
        forced,inline=body(edge,'portable_solve')
        body(edge,'exact_solve')
        assert 'ccmp' in callee and 'ldp' in callee and 'stp' in callee
        assert re.search(r'\bbl\s+\S+ <_plain_right_row>',outline)
        assert plain==forced and 'right_row' not in inline and 'right_row' not in ordinary
        _,original=body(d/'timed','laser_cache_use')
        _,imported=body(d/'timed','copied_cache_use')
        body(d/'timed','direct_cache_use')
        assert '<_laser_decode_inst>' in original and 'decode_inst' not in imported
        widths(d)
    assert placements[0]==placements[1][::-1]


if __name__=='__main__':
    check(Path(sys.argv[1]).resolve())
