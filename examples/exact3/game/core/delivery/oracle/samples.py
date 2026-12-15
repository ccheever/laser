"""Keep a readable copy of the small mixed traces. Regenerate the large pages in scratch."""
from pathlib import Path
import struct


def samples():
    yield 'mode,op,input_or_confirmed,taken_messages,taken_cues,steps,digest,messages,cues'
    for mode in (1, 2, 3):
        data = Path(f'mixed_{mode}.bin').read_bytes()
        pos = 0

        def blob():
            nonlocal pos
            size, = struct.unpack_from('<I', data, pos)
            pos += 4
            chunk = data[pos:pos + size]
            pos += size
            return chunk.hex()

        while pos < len(data):
            op = data[pos]
            pos += 1
            arg = messages = cues = ''
            if op < 4:
                arg = blob()
            if op in (4, 5):
                arg, = struct.unpack_from('<Q', data, pos)
                pos += 8
                if op == 4:
                    messages, cues = blob(), blob()
            steps, digest, m, c = struct.unpack_from('<QQII', data, pos)
            pos += 24
            event = ('message', 'cue', 'scan', 'search', 'take', 'discard', 'clone')[op]
            yield f'{mode},{event},{arg},{messages},{cues},{steps},{digest:016x},{m},{c}'
        assert pos == len(data)


if __name__ == '__main__':
    print(*samples(), sep='\n')
