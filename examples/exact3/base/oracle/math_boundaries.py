"""Private arithmetic boundary tests supplementary to the libm answers.

Evaluate the K predicates themselves with selected intermediate operands.
This allows direct checks of routing and rounding decisions when two
paths produce the same final bits. Do not use the result as a public
numerical comparison. Line numbers refer to the immutable 005 sources.
"""
import re

# File, source line, expected boolean, typed assignments. Each probe
# takes the expression from the program under test, including mutations.
# Fixed values are exact binary boundaries, not rounded decimal estimates.
CASES = """
binary 82 1 v:f64=1024.0
binary 84 0 x:u64=0x3c90000000000000
binary 105 1 x=0xc3160000
cube 19 0 a:f64=0.0 t:f64=f64_from_bits(0x3ca0000000000000)
cube 19 0 a:f64=f64_from_bits(0x3cc0000000000000) t:f64=f64_from_bits(0x3ca0000000000000)
cube 56 0 dy:f64=0.0
cube 61 0 dy:f64=0.0
cube 67 1 m:u64=1073741824
cube 67 0 m:u64=2147483648
cube 69 0 near:u64=0x3ff0000000000000 y1:f64=1.0 dy:f64=f64_from_bits(0x3c30000000000000) zz:f64=2.0
cube 69 1 near:u64=0x3ff0000000000000 y1:f64=1.0 dy:f64=0.0 zz:f64=2.0
cube 84 0 a=0x800000
elementary 101 1 x=0x7f800000
elementary 107 0 x=0x80000000
fused 40 1 a:BaseMathWide=BaseMathWide(hi:0,lo:1) t=63
fused 55 1 shift:i32=1
fused 57 1 a:BaseMathWide=BaseMathWide(hi:0,lo:7)
fused 57 0 a:BaseMathWide=BaseMathWide(hi:0,lo:5)
fused 73 0 a:u64=0x7ff8000000000000 inf:u64=0x7ff0000000000000 quiet:u64=0x8000000000000
fused 101 0 lo:u64=7 r:BaseMathWide=BaseMathWide(hi:1,lo:7)
integral 9 1 e=1075 bias=1023 p=52 a:u64=0x4330000000000000
logarithm 19 0 hx:u64=0x3ca00000
logarithm 26 0 bits:u64=0x10000000000000
logarithm 32 0 mode=1 k:i32=54
logarithm 34 1 k:i32=2
logarithm 79 0 bits=0x3ed413d0 x:f32=f32_from_bits(0x3ed413d0) zero:f32=0.0
logarithm 79 1 bits=0xbe95f619 x:f32=f32_from_bits(0xbe95f619) zero:f32=0.0
logarithm 91 0 mode=1 k:i32=25
logarithm 93 1 k:i32=2
power 53 0 j=0x3988e
power 89 1 y:f64=f64_from_bits(0x7ff0000000000000)
power 125 0 z:f64=1024.0 ph:f64=1024.0 pl:f64=-0.000000000000001
power 126 1 z:f64=-1075.0 ph:f64=-1075.0 pl:f64=0.0
power 145 1 hi=0x3fe00000
remainder 27 0 a:u64=0x7ff8000000000000
remainder 44 0 bits:u64=0xfff0000000000000
remainder 51 0 a=0x7fc00000
roots 23 0 ex:u64=1087 ey:u64=1023
roots 27 0 ex:u64=1533
roots 31 0 ey:u64=573
roots 46 1 x:u64=0xbff0000000000000
roots 52 1 x=0xbf800000
roots 65 0 b=0x7fc00000 a=0x7fc00001
roots 69 1 a=0x3f800000 b=0
roots 69 1 a=0x800000 b=0
roots 69 1 a=0x7f800000 b=0x7f000000
single 57 1 i=7
single 68 0 extra=1
single 203 1 m=0x4b000000
single 376 1 m=0x39000000
single 411 1 ix=0x7f800000
single 412 1 x:f32=1.0 one:f32=1.0
single 466 0 ix=0x3f800000
single 528 0 total:f32=128.0 upper:f32=128.0 pl:f32=-0.0000001 ph:f32=128.0 pow_ovt:f32=4.2995665694e-08
single 529 0 total:f32=-150.0 lower:f32=-150.0 pl:f32=0.0000001 ph:f32=-150.0
single 553 1 iy=0 x:f32=2.0 one:f32=1.0
single 556 1 iy=0x7f800000
single 560 1 y:f32=1.0 one:f32=1.0
single 575 0 huge:bool=true ix=0x3f7ffff8
single 575 0 huge:bool=true ix=0x3f800007
single 620 0 k:i32=56
trig 27 0 ix=0x3e400000
trig 27 1 ix=1
trig 31 1 ix=0x40038000
trig 43 1 ix=0x3fdc0000
trig 57 1 x:f64=f64_from_bits(0x7ff8000000000001) y:f64=0.0
trig 186 1 top=0x1000000
trig 202 1 ix=0x413921fb
trig 217 0 medium:bool=true ex=1039 hi:f64=1.0
trig 223 1 ex=1023 hi:f64=0.0
trig 251 1 ix=0x3e46a09d
trig 310 1 x:f64=f64_from_bits(0x3fe5942800000000)
"""

def tests(name,source):
    lines=source.splitlines()
    code=[]
    for index,case in enumerate(CASES.strip().splitlines()):
        module,line,want,*variables=case.split()
        if module!=name:
            continue
        expr=lines[int(line)-1].strip()
        if expr.startswith(('if ','else if ')):
            expr=expr.split('if ',1)[1]
            depth=0
            for pos,c in enumerate(expr):
                if c=='(':
                    depth+=1
                elif c==')':
                    depth-=1
                elif c==':' and depth==0:
                    expr=expr[:pos]
                    break
        else:
            expr=re.sub(r'^(?:return |direct=|let big=)','',expr)
        code.append(f'pub fn test_base_decision_{index}() -> bool:')
        for v in variables:
            var,initial=v.split('=',1)
            if ':' not in var:
                var+=':u32'
            code.append('\tlet '+var+'='+initial)
        code.append('\treturn ('+expr+')=='+('true' if want=='1' else 'false'))
    if name=='trig':
        # Near 2 pi, the first split and the extra cancellation pass
        # have identical high bits but different low residuals.
        code.append("""pub fn test_base_reduce_tail() -> bool:
	let v=base_m_reduce(a: f64_from_bits(0x401921fa00000000), ix: 0x401921fa)
	return f64_to_bits(v.r)==0xbed54442d184698a and f64_to_bits(v.tail)==0x3b7ccf0000000000""")
    if name=='binary':
        code.append('pub fn test_base_exp2f_end() -> bool:\n\treturn base_m_exp2f_entry(32)==0.0')
    return '\n'.join(code)+'\n'
