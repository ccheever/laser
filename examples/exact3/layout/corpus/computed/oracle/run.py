from group import *
from source import *

def suite(data):
    src=[(folder/'replay.lsrk').read_text()]
    for i,(tag,*args) in enumerate(data):
        if tag=='percent':
            p,binary,f,debug,read_value,browser,errors=args
            packed=words([x if x<2**31 else x-2**32 for x in f])
            call=f'lcm_check_percent(p: {p}, binary: {str(binary).lower()}, packed: {packed}, debug: {raw(debug)}, read: {raw(read_value)}, browser: {raw(browser)}, expected: {raw("".join(errors))}, count: {len(errors)}, first: {len(errors[0]) if errors else 0})'
        elif tag=='field':
            row,f,debug,expected=args
            packed=words([x if x<2**31 else x-2**32 for x in f])
            call=f'lcm_check_field(row: {row}, packed: {packed}, debug: {raw(debug)}, expected: {raw(expected)})'
        elif tag=='decimal':
            (lo,hi,exp),answer=args
            call=f'lcm_decimal_test(lo: {lo}, hi: {hi}, exp: {exp}, ok: {str(answer is not None).lower()}, expected: {raw(answer or "")})'
        elif tag=='agree':
            a,b,ok=args
            call=f'lc_computed_agree(a: {raw(a)}, b: {raw(b)})=={str(ok).lower()}'
        elif tag=='threshold':
            cross,excess,w,h=args
            call=f'lc_observe_threshold(excess: {excess}, cross: {str(cross).lower()})=={w+h*65536}'
        else:
            a=b=label=''
            index=row=code=0
            flag=True
            if tag=='name': kind=0; row,expected=args
            elif tag=='expand':
                kind=1
                a,ok,expected=args
                if not ok: code={'balanced repeat()':-2,'repeat(count, tracks)':-3}[expected]
            elif tag=='browser':
                kind=2
                row,a,b,expected=args
                flag=a is not None
            elif tag=='measure':
                kind=3
                row,flag,expected=args
                row%=2**32
            else:
                assert tag=='difference'
                kind=4
                label,index,row,a,b,expected=args
            call=f'lcm_check(kind: {kind}, row: {row}, index: {index}, defined: {str(flag).lower()}, a: {raw(a or "")}, b: {raw(b or "")}, label: {raw(label)}, expected: {raw(expected)}, code: {code})'
        src.append(f'pub fn test_lc_computed_{i}() -> bool:\n\tfacets fuel\n\treturn {call}\n')
    return '\n'.join(src)

def extra():
    adapter=read('fields')+read('adapter').replace('let result = k::lc_computed_agree','if std::env::args().len()>1{return false;}let result = k::lc_computed_agree')
    assert 'args().len()' in adapter
    exe=compile_oracle('computed_native','mod adapter {'+adapter+'}\n'+read('native'),{'computed.rs':read('grammar')},['computed'])
    result=json.loads(run(exe))
    assert b'agreement bypass' in run(exe,'skip',failure=True)
    result['bypass_refused']=True
    return result

faults={
    'precision':('exponent< -19','exponent< -18'),
    'row order':('b"grid-auto-flow"','b"grid-auto-rows"'),
    'units':('if base_compare(a: a.tail(i), b: b.tail(j))!=0','if base_compare(a: a.tail(i), b: b.tail(j))==0'),
    'tolerance':('0.000005*scale','0.000004*scale'),
    'threshold':('5568+%excess','5569+%excess'),
    'label':('b" box "','b" boxes "'),
    'balanced':('if depth!=0: return -2','if depth!=0: return -3'),
    'repeat':('if count==0: return 0','if count==1: return 0'),
    'missing':('if not defined: return','if defined: return'),
    'flow':('index==53 and base_compare','index==52 and base_compare'),
    'border':('72+(index-22)','72+(index-21)'),
    'percent':('f32_from_bits(bits))*100.0','f32_from_bits(bits))*10.0'),
}
verify('computed',modules,suite,faults,extra)
