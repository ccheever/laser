def decode_frame(blob, offset=0):
    if offset < 0 or offset + 3 > len(blob):
        raise ValueError('header')
    kind = blob[offset]
    size = int.from_bytes(blob[offset + 1:offset + 3], 'big')
    next_offset = offset + 3 + size
    if next_offset > len(blob):
        raise ValueError('payload')
    payload = blob[offset + 3:next_offset]
    return kind, payload, next_offset
