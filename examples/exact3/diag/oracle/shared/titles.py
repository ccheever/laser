"""Project the verified K catalogue to alternating id and title frames."""
from pathlib import Path
import sys

data = Path(sys.argv[1]).read_bytes()
i = 0
frames = []
while i < len(data):
    end = i + 4 + int.from_bytes(data[i:i+4], 'little')
    assert end <= len(data)
    frames.append(data[i:end])
    i = end
assert len(frames) % 6 == 1
pairs = b''.join(frames[j] + frames[j+3] for j in range(1,len(frames),6))
literal = ''.join(chr(x) if 32 <= x < 127 and x not in (34,92) else f'\\x{x:02x}' for x in pairs)
print('const DX_TITLES: Slice[u8]=b"' + literal + '"')
