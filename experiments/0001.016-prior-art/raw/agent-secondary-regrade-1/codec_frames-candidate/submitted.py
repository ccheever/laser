def encode_frames(items):
    try:
        items = iter(items)
    except TypeError as exc:
        raise ValueError('items') from exc
    output = bytearray()
    for item in items:
        try:
            kind, payload = item
        except (TypeError, ValueError) as exc:
            raise ValueError('frame') from exc
        if not isinstance(kind, int) or not 0 <= kind <= 255:
            raise ValueError('kind')
        if not isinstance(payload, bytes) or len(payload) > 65535:
            raise ValueError('payload')
        size = len(payload)
        output.append(kind)
        output.extend(size.to_bytes(2, 'big'))
        output.extend(payload)
    return bytes(output)
