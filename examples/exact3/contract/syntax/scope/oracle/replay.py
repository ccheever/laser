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
if __name__=='__main__':print(''.join(tests()))
