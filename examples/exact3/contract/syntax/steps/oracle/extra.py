"""Additional endpoints, leaving the original mutation corpus immutable."""
import struct

cases = []
def add(line):
    cases.append('test "bounds"\n  ' + line + '\n')

for n in (-2147483649, -2147483648, -2147483647, -1, 0, 1, 1.5, 2147483647, 2147483648):
    add(f'tap "x" history {n}')
for n in (0, 1, 1.5, 4294967294, 4294967295, 4294967296):
    for line in ['expect state a.{} == -0', 'fail fetch "a" times {}',
                 'fail call "a" as unavailable times {}', 'expect perf query a == {}',
                 'clock until state x.{} == true within 1']:
        add(line.format(n))
for n in (9223372036854774784, 9223372036854775808, 18446744073709549568,
          18446744073709551616, 18446744073709551617):
    add(f'tap midi "in" {n}')
for n in ('-1','-0','0','0.001','1'):
    for line in ['tap "x" mediasession "seekto" {}', 'tap "x" pinch {}',
                 'expect layout "x" width == {}', 'tap midi "in" clock 1 {}',
                 'expect sound has "a" gain {}', 'type "x" key "a" for {}']:
        add(line.format(n))
for n in (99, 100, 101, 598, 599, 600, 599.5):
    add(f'request GET "/" expect {n}')
for n in (204,205,304):
    for body in ('""','"x"'):
        add(f'answer fetch "x" with {n} {body}')
for n in (0,1,999,1000,1001):
    cases.append(f'font "range"\n  1 {n} italic = "a"\n')
for n in (0,1,3599999,3600000,3600001):
    add(f'clock until state x == -0 within {n}')
for n in range(32):
    if n not in (10,13):
        add('request POST "/" ["x' + chr(n) + 'y"]')
for n in range(256):
    add(f'tap midi "in" {n:02x}')
for n in (127,128,129):
    add('request POST "/" ' + '{"x":'*n + 'true' + '}'*n)
# Include the exact three audit inputs, adjacent values, and the same
# Unicode classes in the second reader of the shared whitespace table.
for name in ("X-Zed", "A-YZ", "Z", "z", "[", "@", "a", "CONTENT-TYPE"):
    cases.append(f'test "r"\n  answer fetch "/x" with 200 header "{name}" "v"\n')
for char in ("\t", "\x1f", " ", "~", "\x7f", "\x80", "é"):
    cases.append(f'test "r"\n  answer fetch "/x" with 200 header "x" "a{char}b"\n')
cases.append('test "r"\n  prefer midi.inputs "\u00a0keys\u3000, pads"\n')
for char in (" ", "\u0085", "\u00a0", "\u1680", "\u2003", "\u200b",
             "\u2028", "\u202f", "\u205f", "\u3000", "\ufeff"):
    add(f'prefer midi.inputs "{char}keys{char},{char}" midi.outputs "{char}pads{char}"')
    add(f'tap "a" drag 1 1 during "{char}tree"')
    add(f'tap "a" drag 1 1 during "screenshot{char}x{char}over"')
for kind, word in (("fetch", "timeout"), ("call", "unavailable")):
    add(f'fail {kind} "x" as "{word}" times 1')
    add(f'fail {kind} "x" as {word} times 1')
with open('cases.bin','wb') as f:
    for s in cases:
        b = s.encode()
        f.write(struct.pack('<4I',len(b),1,1,7)+b)
print(len(cases), 'supplemental cases')
