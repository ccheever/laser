"""Deterministic independent compression families and malformed byte fuzz."""
import random
import zlib

def cases():
    rng = random.Random(0x6a746577)
    strategies = [zlib.Z_DEFAULT_STRATEGY,zlib.Z_FIXED,zlib.Z_HUFFMAN_ONLY,zlib.Z_RLE]
    for i in range(160):
        size = [0,1,2,7,8,15,16,31,256,257,258,4096,16384][i%13]
        if i%4 == 0:
            data = rng.randbytes(size)
        elif i%4 == 1:
            pattern = rng.randbytes(1+i%63)
            data = (pattern*(size//len(pattern)+1))[:size]
        elif i%4 == 2:
            data = bytes(rng.randrange(16) for _ in range(size))
        else:
            data = bytes((j*j+i)%251 for j in range(size))
        compressor = zlib.compressobj(level=i%10,wbits=9+i%7,strategy=strategies[(i//4)%4])
        wire = compressor.compress(data)+compressor.flush(zlib.Z_SYNC_FLUSH)
        yield 'generated-valid',wire,size
        yield 'generated-slack',wire,size+512
        if size:
            yield 'generated-cap',wire,size-1
    for i in range(2048):
        yield 'random-block-bytes',b'\x78\x9c'+rng.randbytes(i%97)+b'\0\0\0\xff\xff',4096
    # A complete RFC 1950 stream is accepted by stock inflaters, but is outside
    # the gateway's BFINAL=0 profile even with a correct checksum.
    yield 'final-stream-with-trailer',zlib.compress(b'complete stream'),1024
