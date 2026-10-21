def decode_u64(blob, offset=0):
    if not isinstance(offset, int) or offset < 0 or offset >= len(blob):
        raise ValueError('offset')
    value = 0
    for index in range(10):
        if offset >= len(blob):
            raise ValueError('truncated')
        byte = blob[offset]
        offset += 1
        if index == 9 and byte > 1:
            raise ValueError('overflow or too long')
        payload = byte & 127
        value |= payload << (7 * index)
        if byte < 128:
            if index > 0 and payload == 0:
                raise ValueError('non-minimal')
            return value, offset
    raise ValueError('too long')
