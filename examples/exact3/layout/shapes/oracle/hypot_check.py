"""Bind every K answer to both recorded platform streams by digest."""
import hashlib
import os
from pathlib import Path
import random
import struct
import subprocess
import zlib
from rounding import rounded

d = Path(os.environ["TMPDIR"])
(d / "platforms.raw").write_bytes(zlib.decompress(Path("oracle/platforms.z").read_bytes()))
r = random.Random(912513)
with (d / "general.bin").open("wb") as out:
    for i in range(100000):
        a = r.randrange(0x7ff0000000000000)
        b = r.randrange(0x7ff0000000000000)
        if i % 2:
            b = (b & ((1 << 52)-1)) | (max(0, (a >> 52)-r.randrange(30)) << 52)
        if i % 7 == 0:
            a, b = a & ((1 << 53)-1), b & ((1 << 53)-1)
        if i % 3:
            a, b = b, a | (1 << 63)
        out.write(struct.pack("<QQQ", a, b, rounded(a,b)))

abi = d / "native"
subprocess.run(["rustc", "--edition", "2021", "-O", "oracle/hypot_check.rs",
                "-C", f"link-arg={abi / 'library.o'}", "-o", d / "hypot_check"],
               env=dict(os.environ, SHAPE_ABI=str(abi)), check=True)
subprocess.run([d / "hypot_check"], check=True)
for name, digest in [
    ("mac", "f41e733d5daf45839fc56137076eee3257d5a610202382468be4c772b2d66378"),
    ("linux", "61eaa69ea8df6f6db4caeb3756762ecdb51fccd78ea96a1de8e5192e6659b3a1"),
]:
    assert hashlib.sha256((d / f"k-{name}.bin").read_bytes()).hexdigest() == digest
    print(name, "stream verified", digest)
