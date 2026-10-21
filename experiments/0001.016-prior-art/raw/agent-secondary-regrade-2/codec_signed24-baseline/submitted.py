def encode_i24(value):
    if not isinstance(value, int) or not -8388608 <= value <= 8388607:
        raise ValueError('range')
    return (value & 0xffffff).to_bytes(3, 'big')

def decode_i24(blob, offset=0):
    if not isinstance(offset, int) or offset < 0 or offset + 3 > len(blob):
        raise ValueError('truncated')
    value = int.from_bytes(blob[offset:offset + 3], 'big')
    if value >= 0x800000:
        value -= 0x1000000
    return value, offset + 3
