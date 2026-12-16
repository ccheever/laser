from pathlib import Path
import struct
here=Path(__file__).parent
def blob(xs):
    return 'b"'+''.join('\\x%02x'%i for i in xs)+'"'
def words(xs):
    return blob(struct.pack('<%dI'%len(xs),*map(int,xs)))
def tests():
    yield (here/'replay.lsrk').read_text()
    yield (here/'boundaries.lsrk').read_text()
    for i,line in enumerate((here/'vectors.txt').read_text().splitlines()):
        yield f'pub fn test_cs_doc_{i}() -> bool:\n  return cs_test_document({words(line.split())})\n'
    for i,line in enumerate((here/'roles.txt').read_text().splitlines()):
        s,_,v=line.partition(' ')
        yield f'pub fn test_cs_role_{i}() -> bool:\n  return cs_test_roles(s:{blob(bytes.fromhex(s))},raw:{words(v.split())})\n'
    for i,line in enumerate((here/'clock.txt').read_text().splitlines()):
        name,q,visible,local,expected=line.split()
        yield f'pub fn test_cs_clock_{i}() -> bool:\n  return cs_clock_decide(name:b"{name}",quoted:{q},visible:{visible},shadowed:{local})=={expected}\n'

def edges():
    yield (here/'edges.lsrk').read_text()
    yield 'pub fn test_cs_slots_inverse() -> bool:\n'
    for j in range(1,28):
        p=5**j
        yield f'  if num_inverse({j})!={hex((1<<(63+p.bit_length()))//p)}: return false\n'
    yield '  return true\n'
    # Adjacent midpoint cases, including a nonzero digit after the 800-digit window.
    from decimal import Decimal,localcontext
    with localcontext() as ctx:
        ctx.prec=1200
        mid=[str(Decimal(1)+Decimal(k)*Decimal(2)**-53) for k in (1,3)]
        mid+=[str(Decimal(k)*Decimal(2)**-1075) for k in (1,3,5)]
        numbers=mid+[mid[0]+'0'*800+'1','1e-28','5e-324','1.25','2.2250738585072014e-308','1.7976931348623157e308']
        for i,s in enumerate(numbers):
            bits=struct.unpack('<Q',struct.pack('<d',float(s)))[0]
            yield f'pub fn test_cs_slots_bits_{i}() -> bool:\n  let d=num_parse_f64(b"{s}")\n  return d.status==0 and d.bits=={hex(bits)}\n'
if __name__=='__main__':print(''.join(tests())+''.join(edges()))
