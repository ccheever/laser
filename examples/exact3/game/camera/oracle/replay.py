import struct
from pathlib import Path
data=b''.join(struct.pack('<I',int(word)) for word in Path('oracle/rect.tsv').read_text().split())
print('pub fn test_cam_rect() -> bool:')
print('\treturn cam_rect_vectors(b"'+''.join('\\x%02x'%x for x in data)+'")')
groups=Path('oracle/rigs.tsv').read_text().strip().split('\n\n')
for i,g in enumerate(groups):
    data=b''.join(struct.pack('<I',int(word)) for word in g.split())
    print(f'pub fn test_cam_rigs_{i}() -> u32:')
    print('\treturn cam_replay(b"'+''.join('\\x%02x'%x for x in data)+'")')
for line in Path('oracle/digest.tsv').read_text().splitlines():
    n,h=line.split()
    if int(n)<=2:
        print(f'pub fn test_cam_digest_{n}() -> bool:')
        print(f'\treturn cam_digest({n})==0x{h}')
