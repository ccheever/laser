import struct
from pathlib import Path
data=b''.join(struct.pack('<I',int(word)) for word in Path('oracle/rect.tsv').read_text().split())
print('pub fn test_cam_rect() -> bool:')
print('\treturn cam_rect_vectors(b"'+''.join('\\x%02x'%x for x in data)+'")')
