"""Optional native probe for wide Rust slices, after check.sh k-only."""
from check import inputs, lower, oracle, run, work
import hashlib
import shutil
import struct

assert struct.calcsize('P') == 8, "wide inputs require a 64-bit host"
inputs()
for name in ('wide_probe.rs','mapping.c'):
    shutil.copy(oracle/name,work)
shutil.copy(lower/'font_axes.rs',work/'stock_axes.rs')
shutil.copy(oracle/'adapter/font_axes.rs',work/'loan_axes.rs')
stock=(lower/'sounds.rs').read_text()
wav=stock[stock.index('#[derive(Debug, PartialEq)]'):stock.index('impl Lowerer')]
def parse(body):
    return body[body.index('pub(crate) fn parse('):].split('#[cfg(test)]',1)[0]
(work/'stock_wav.rs').write_text(wav+parse(stock))
(work/'loan_wav.rs').write_text(parse((oracle/'adapter/sounds.rs').read_text()))
run('cc','-c','mapping.c','-o','mapping.o',log='mapping')
run('rustc','-O','--edition=2024','wide_probe.rs','-C','link-arg=mapping.o',
    '-Lnative=.','-lstatic=assets',log='wide_compile')
# Trailing chunks are part of the hash even after parsing has stopped.
header = bytes.fromhex("524946460000000057415645666d7420100000000100010080bb000000770100020010006461746108000000")
payload = header + bytes(range(256))*4096
(work/'hash-input').write_bytes(payload)
lengths = [65535, 65536, 65537, 65591, 65592, 65599, 65600, 131072, len(payload)]
answers = run('./wide_probe', *map(str,lengths), log='wide')
assert [line for line in answers.splitlines() if line.startswith("digest ")] == [
    f"digest {n} {hashlib.sha256(payload[:n]).hexdigest()}" for n in lengths]
print(answers,end='')
