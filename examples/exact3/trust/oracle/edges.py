"""Generate inputs only. ring supplies the verdict on every tuple."""
from hashlib import sha512
from pathlib import Path

P = 2**255 - 19
L = 2**252 + 27742317777372353535851937790883648493
D = -121665 * pow(121666, -1, P) % P
identity = (0, 1)
B = (15112221349535400772501151409588531511454012693041857206046113283949847762202,
     4 * pow(5, -1, P) % P)

def le(x):
    return x.to_bytes(32, 'little')

def encode(point):
    x, y = point
    return le(y | ((x & 1) << 255))

def add(a, b):
    x, y = a
    u, v = b
    k = D*x*y*u*v % P
    return ((x*v+y*u)*pow(1+k, -1, P) % P, (y*v+x*u)*pow(1-k, -1, P) % P)

def mul(n, p=B):
    q = identity
    while n:
        if n & 1:
            q = add(q, p)
        p = add(p, p)
        n >>= 1
    return q

# A name that begins `k:` is also replayed in K; every vector is compared
# with ring by the native check.
def vector(name, key, sig, msg=b''):
    print(name, key.hex(), sig.hex(), msg.hex())

# RFC 8032 section 7.1 (the TEST 1024 message is 1023 bytes).
rfc = [
    ('rfc1', 'd75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a',
     'e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e065224901555fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b', b''),
    ('rfc2', '3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c',
     '92a009a9f0d4cab8720e820b5f642540a2b27b5416503f8fb3762223ebdb69da085ac1e43e15996e458f3613d0f11d8c387b2eaeb4302aeeb00d291612bb0c00', b'\x72'),
    ('rfc3', 'fc51cd8e6218a1a38da47ed00230f0580816ed13ba3303ac5deb911548908025',
     '6291d657deec24024827e69c3abe01a30ce548a284743a445e3680d7db5ac3ac18ff9b538d16f290ae67f760984dc6594a7c15e9716ed28dc027beceea1ec40a', b'\xaf\x82'),
    ('rfc1024', '278117fc144c72340f67d0f2316e8386ceffbf2b2428c9c51fef7c597f1d426e',
     '0aab4c900501b3e24d7cdf4663326a3a87df5e4843b2cbdb67cbf6e460fec350aa5371b1508f9f4528ecea23c436d94b5e8fcd4f681e30a6ac00a9704a188a03',
     bytes.fromhex(Path(__file__).with_name('rfc1024.hex').read_text())),
    ('rfcsha', 'ec172b93ad5e563bf4932c70e1245034c35467ef2efd4d64ebf819683467e2bf',
     'dc2a4459e7369633a52b1bf277839a00201009a3efbf3ecb69bea2186c26b58909351fc9ac90b3ecfdfbc7c66431e0303dca179c138ac17ad9bef1177331a704', sha512(b'abc').digest()),
]
# Wycheproof-style malleability, altered lengths and encodings.
for name, public, signature, message in rfc:
    key, sig = bytes.fromhex(public), bytes.fromhex(signature)
    vector(name, key, sig, message)
    vector('extended', key, sig, message+b'\0')
    vector('neg_r', key, sig[:31]+bytes([sig[31]^128])+sig[32:], message)
    vector('neg_a', key[:31]+bytes([key[31]^128]), sig, message)
    s = int.from_bytes(sig[32:], 'little')
    for i in range(1, 16):
        vector('plus_l', key, sig[:32]+le(s+i*L), message)
    for n in [0, 1, 31, 33, 64]:
        vector('key_size', (key*2)[:n], sig, message)
    for n in [0, 1, 32, 63, 65, 96, 128]:
        vector('sig_size', key, (sig*2)[:n], message)

I = encode(identity)
vector('t1', bytes.fromhex('dd53016adc79772b2e59921adac2de607da4479281b44b5237e6b4606796d473'),
       bytes.fromhex('f794cb1606747454489552158911d7a3e7e6617dcc4b9194412da89783d15c2f079feedf9a081859ceb39b2866435476bd550447c39986260bcca38da3a48217'))
vector('t2', I, le(1+2**255)+le(0), b'\0')
for n in [0, 1, L-1, L, L+1, 2*L, 8*L, 15*L, 2**252, 2**253-1, P, 2**256-1]:
    vector('t4' if n == 2**252 else 'scalar', I, encode(mul(n))+le(n))

# Project a curve point to the order-eight subgroup and enumerate it.
for y in range(2, 100):
    square = (y*y-1)*pow(1+D*y*y, -1, P) % P
    x = pow(square, (P+3)//8, P)
    if x*x % P != square:
        x = x * pow(2, (P-1)//4, P) % P
    if x*x % P == square:
        torsion = mul(L, (x, y))
        if mul(4, torsion) != identity:
            break
assert mul(8, torsion) == identity
points = [mul(i, torsion) for i in range(8)]
encodings = {encode(t) for t in points}
encodings.update(le(y+sign*2**255) for y in (0, 1, P-1, P, P+1) for sign in (0, 1))
assert len(encodings) == 14
for a in sorted(encodings):
    for r in sorted(encodings):
        for i in range(12):
            vector('torsion', a, r+le(0), bytes([i]))
    for t in points:
        for n in range(10):
            vector('mixed_r', a, encode(add(mul(n), t))+le(n))
for i in range(64):
    for r in (le(0), I):
        vector('zero', le(0), r+le(0), bytes([i]))
for y in [*range(P-3, 2**255), *range(24)]:
    for sign in [0, 1]:
        for r in (I, le(0)):
            vector('field', le(y+sign*2**255), r+le(0))
for t in points:
    a = encode(add(B, t))
    for r in sorted(encodings):
        h = int.from_bytes(sha512(r+a).digest(), 'little') % L
        vector('mixed_a', a, r+le(h))

# A signer with a known scalar. `fitted` gives the S for which the verifier
# recomputes exactly R0, whatever bytes the signature carries as R.
def digest(*parts):
    return int.from_bytes(sha512(b''.join(parts)).digest(), 'little')

a = digest(b'exact3 k port key') % L
A = encode(mul(a))
r0 = digest(b'exact3 k port nonce') % L
R0 = encode(mul(r0))

def fitted(r_bytes, message):
    return (r0 + digest(r_bytes, A, message) % L * a) % L

message = b'fitted'
s0 = fitted(R0, message)
vector('k:fit_valid', A, R0+le(s0), message)
# Each bit of R alone: the recomputed point differs from the bytes in that bit.
for bit in range(256):
    r = bytearray(R0)
    r[bit >> 3] ^= 1 << (bit & 7)
    r = bytes(r)
    replay = bit in (0, 1, 16, 17, 127, 253, 254, 255)
    vector('k:fit_r_bit' if replay else 'fit_r_bit', A, r+le(fitted(r, message)), message)
# A valid S with one of its three high bits set is S plus a multiple of 2^253.
for bit in (253, 254, 255):
    vector('k:s_high_bit', A, R0+le(s0+2**bit), message)
# Each bit of the scalar: S = 2^k under the identity key, and all of bits
# 0 to 251 together.
point = B
for bit in range(253):
    vector('k:s_bit', I, encode(point)+le(2**bit))
    point = add(point, point)
vector('k:s_low_bits', I, encode(mul(2**252-1))+le(2**252-1))
# One of each class above for the K replay: every encoding of a small-order
# point as the key and as R, the all-zero key, keys with y at and past p, and
# mixed-order keys and R.
for e in sorted(encodings):
    vector('k:torsion_key', e, I+le(0), b'\0')
    vector('k:torsion_r', I, e+le(0), b'\0')
for i in range(4):
    for r in (le(0), I):
        vector('k:zero_key', le(0), r+le(0), bytes([i]))
for y in (P-1, P, P+1, 2**255-1):
    for sign in (0, 1):
        vector('k:field_key', le(y % 2**255+sign*2**255), I+le(0))
t = points[1]
vector('k:mixed_r', I, encode(add(mul(5), t))+le(5))
vector('k:mixed_r', encode(t), encode(add(mul(5), t))+le(5))
mixed = encode(add(B, t))
for r in sorted(encodings)[:4]:
    vector('k:mixed_a', mixed, r+le(digest(r, mixed) % L))
# The all-zero key encodes a point of order four. With R the identity and S
# zero the equation holds when the challenge is a multiple of four, so ring
# accepts about one message in four.
for i in range(4, 20):
    vector('k:zero_key', le(0), I+le(0), bytes([i]))
