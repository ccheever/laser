"""Public process errors, output boundaries and serve mode against the pinned CLI."""
from pathlib import Path
import os
import subprocess

root = Path(os.environ["TMPDIR"])
cases = [
    b"", b"\n", b"\xff", b"\xc0\x80", b"\r\n", b"[", b"{", b'"', b"0.",
    b"1e", b"1e400", b"-1e-500", b"[1,]", b'{"a" 0}', b"{} x",
    b'"\\uD800"', b'"\\uDE00"', b'"\\u+012"', b'"\\n\x01"', b'"\\x"',
    b"["*127+b"]"*127, b"["*128+b"]"*128, b'{"op":"get","root":"relative"}',
    b'{"op":"list"}\n{"op":"get"}\n', b'{"op":"get"}\n\xff\n',
    b'{"root":"relative","op":"put","bytes":"!"}\r\n',
] + [b'"'+bytes([c])+b'"' for c in range(256)]
count = 0
for args in ([], ["--serve-reads"], ["--serve-read"]):
    for wire in cases:
        def reply(binary):
            p = subprocess.run([root/binary, *args], input=wire, capture_output=True, timeout=10)
            return p.returncode, p.stdout, p.stderr
        rust = reply("rust-filesystem")
        k = reply("filesystem")
        assert k == rust, (args, wire, rust, k)
        count += 1
print(count, "CLI status and stream comparisons matched")
