"""python3 look.py FOLDER, for verify.sh: is there anything in the answer of the prover or in what was built that the argument in NOTES.md
does not cover? Whatever isn't on a list here is refused."""
import re
import subprocess
import sys

work = sys.argv[1]


def fail(why):
    sys.exit('not shown: ' + why)


def run(*command):
    done = subprocess.run(command, stdout=subprocess.PIPE, stderr=subprocess.PIPE, universal_newlines=True)
    if done.returncode or done.stderr.strip():
        fail('%s: %s' % (' '.join(command), done.stderr))
    return done.stdout


# What the prover said. Any other line, like one on whose word an answer stands, is something that nobody here has thought of.
said = [line for line in open(work + '/said').read().splitlines() if line.strip()]
whole = [re.fullmatch(r'(\d+) of (\d+) functions fail no check, whatever they are given \(.*\)', line) for line in said]
stack = [re.fullmatch(r'Stack: at most (\d+) KB', line) for line in said]
known = (r'What C hands to \d+ of these is looked at before that begins, and there the program stops at a null, at two things that overlap, '
         r'if one may change or at more than 2,147,483,647 elements|Shown: .*'
         r'|\d+ of \d+ functions have an answer after \d+ s\. What is known is kept, also if this is stopped')
for line, a, b in zip(said, whole, stack):
    if not (a or b or re.fullmatch(known, line)):
        fail('the prover says something that is not known here: ' + line)
if [m.group(1) == m.group(2) and int(m.group(1)) > 0 for m in whole if m] != [True]:
    fail('the prover does not say it of all functions')
if [int(m.group(1)) <= 64 for m in stack if m] != [True]:
    fail('no bound of 64 KB for the stack')

# Laser's load of a short piece into lanes, `u8x16(xs[i..<n], 0)`, reads 16 bytes wherever they lie in one page. So it also reads bytes that nobody
# handed over, and the prover does not say so.
if re.search(r'\bshort_V', open(work + '/shuttle.c').read()):
    fail('a short piece is loaded into lanes, and that reads what lies behind it')

# The door: all of its code. It makes the lengths of the lower halves of their registers, and jumps to one of Laser's functions.
begins = {int(line.split()[0], 16): line.split()[-1] for line in run('nm', '-gU', work + '/door.o').splitlines()}
code, here = {}, None
for line in run('objdump', '-d', '-r', '--no-show-raw-insn', work + '/door.o').splitlines():
    step = re.fullmatch(r'\s*([0-9a-f]+):\s+(\S.*)', line)
    if step:
        what = re.sub(r'\s+', ' ', re.sub(r'<.*>|0x[0-9a-f]+', '', step.group(2))).strip()
        if int(step.group(1), 16) in begins and not what.startswith('ARM64_RELOC'):
            here = code.setdefault(begins.pop(int(step.group(1), 16)), [])
        if here is None:
            fail('door.c has code of its own in front of its functions')
        here.append(what)
laser = {line.split()[-1] for line in run('nm', '-gU', work + '/shuttle.o').splitlines()}
lengths = {'_ds_set': ['w2'], '_ds_pull': ['w2', 'w4'], '_ds_dip': []}
if set(code) != set(lengths) or begins:
    fail('door.c has other functions: ' + ', '.join(sorted(code)))
for name, registers in lengths.items():
    *cut, jump, to = code[name]
    if sorted(cut) != ['mov %s, %s' % (r, r) for r in registers] or jump != 'b':
        fail('%s in door.c does more than it should: %s' % (name, '; '.join(code[name])))
    if not to.startswith('ARM64_RELOC_BRANCH26 ') or to.split()[-1] not in laser:
        fail('%s in door.c leads elsewhere: %s' % (name, to))

# The library: what it offers and takes, and that nothing in it can be written.
library = work + '/shuttle.dylib'
if {line.split()[-1] for line in run('nm', '-gU', library).splitlines()} != set(lengths):
    fail('the library offers something else than the three functions')
# To say why it stops, and what Clang may use to copy and to clear.
other = {line.split()[-1] for line in run('nm', '-u', library).splitlines()} - {
    '___stderrp', '_abort', '_fprintf', '_fputc', '_memcpy', '_memmove', '_memset', '_bzero'}
if other:
    fail('the library takes something else from the system: ' + ', '.join(sorted(other)))
if [line.split()[0] for line in run('otool', '-L', library).splitlines()[1:]] != ['@rpath/shuttle.dylib', '/usr/lib/libSystem.B.dylib']:
    fail('the library needs another library')
if re.search(r'segname __DATA$', run('otool', '-l', library), re.M):
    fail('the library has memory of its own that can change')
