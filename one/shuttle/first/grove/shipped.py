"""python3 -B shipped.py shuttle.c shuttle.h shuttle.dylib

`stops` asks about the program as it is written. This looks at what becomes of it: the C that Laser makes, and the
machine code of the finished library. It ends with 0 only if it knows all that it finds there.
"""
import re
import subprocess
import sys


def refuse(why):
    sys.exit('not shown: ' + why)


def output(*command):
    done = subprocess.run(command, stdout=subprocess.PIPE, stderr=subprocess.PIPE, universal_newlines=True)
    if done.returncode or not done.stdout.strip():
        refuse('%s says nothing: %s' % (command[0], done.stderr.strip()))
    return done.stdout


c, header, library = open(sys.argv[1]).read(), open(sys.argv[2]).read(), sys.argv[3]

# 1. The C. The prover may be given another body of a helper than the one that ships. For a helper that is only handed
# numbers that is no matter here, as it can reach no memory. One that is handed an address may read more than what was
# asked about: `u8x16(xs[a..<b], 0)` is one, and reads over the end of xs. So there may be none, and no assembly.
includes = re.findall(r'^\s*#\s*include\s*(\S+)', c, re.M)
if len(includes) != 1 or not re.search(r'/rt\.h"$', includes[0]):
    refuse('the C includes something else than rt.h: %s' % ' '.join(includes))
program = re.sub(r'"(\\.|[^"\\\n])*"', '""', c[c.index('rt.h"') + 5:])
if re.search(r'\b(__asm__|__asm|asm)\b', program):
    refuse('there is assembly in the C, and the prover has not seen it')
for name, takes in re.findall(r'\b(\w+)\s*\(([^(){};]*)\)\s*\{', program):
    if name not in ('if', 'while', 'for', 'switch') and not re.match(r'(f|door)_', name) and re.search(r'\*|\bS_\w+', takes):
        refuse('the helper %s takes an address, and the prover may have seen another one' % name)
KNOWN = re.compile(r'''f_\w+ | [a-z]+(_[uif](8|16|32|64)|_V\d+_[uif]\d+)+          # own functions, and those that take numbers
    | if|while|for|switch|return|sizeof|aligned|vector_size|neon_vector_type|packed|defined|__has_builtin
    | DOOR|CALLED|LEADS|SIZED|INLINE                                         # what a function is, and how long a piece can be
    | CALL|BACK|HIT                                                          # what `ask` counts, and nothing in what ships
    | wix|stops|apart                                                        # is it an element, stop, is it a place of its own
    | memcpy|memmove|memset                                                  # of a length that `stops` has asked about
    | __attribute__|__builtin_(expect|shufflevector|convertvector|elementwise_\w+|reduce_\w+|neon_vqtbl\d\w*|ia32_pshufb\w+)
    ''', re.X)
for name in sorted(set(re.findall(r'\b([A-Za-z_]\w*)\s*\(', program))):
    if not KNOWN.fullmatch(name) or name.startswith('short_'):
        refuse('nobody has looked at the helper %s' % name)

# 2. What the library has and wants. What a stop needs is there, and `stops` has shown that nobody comes to it. The four
# for memory only come from Clang, for a loop or a copy that has been asked about.
exported, wanted = set(), set()
for line in output('nm', '-m', library).splitlines():
    name = re.search(r' (_\S+)( \(from \S+\))?$', line)
    if '(undefined)' in line:
        wanted.add(name.group(1))
    elif not re.search(r'\((__TEXT,\w+|__DATA_CONST,\w+)\)', line):
        refuse('it has something that can change, or that nobody knows: ' + line)
    elif ' external ' in line:
        exported.add(name.group(1))
if exported != {'_ds_set', '_ds_pull', '_ds_dip'}:
    refuse('it exports ' + ' '.join(sorted(exported)))
extra = wanted - {'___stderrp', '_abort', '_fprintf', '_fputc', '_memcpy', '_memmove', '_memset', '_bzero'}
if extra:
    refuse('it calls ' + ' '.join(sorted(extra)))
sections = re.findall(r'sectname (\S+)\n\s*segname (\S+)', output('otool', '-l', library))
if not sections or any(segment not in ('__TEXT', '__DATA_CONST') for _, segment in sections):
    refuse('it has a part that can be written: %s' % sections)

# 3. Its instructions: none that traps, calls the system or calls through a register.
code, here = {}, None
for line in output('otool', '-tvV', library).splitlines():
    label = re.match(r'(\S+):$', line)
    words = re.match(r'[0-9a-f]{16}\s+(\S+)\s*(.*)', line)
    if label:
        here = code.setdefault(label.group(1), [])
    elif words:
        here.append((words.group(1), re.sub(r'\s*;.*', '', words.group(2)).strip()))
for name, body in code.items():
    for word, _ in body:
        if re.match(r'(brk|hlt|udf|svc|hvc|smc|eret|wf[ei]t?|dcps\d|blr\w*|\.\w+)$', word):
            refuse('there is a `%s` in %s' % (word, name))

# 4. The C boundary. What is exported is a door of Laser that takes no length, or one of door.c. That may do nothing but
# clear the upper half of each register that has a length, and go on to a door of Laser.
doors = {'_' + name: takes.split(',') for name, takes in re.findall(r'^\w+ (\w+)\(([^()]*)\);', header, re.M)}
for name in sorted(exported):
    if name in doors and not any('size_t' in one for one in doors[name]):
        continue
    body = code.get(name, [])
    to = body[-1][1] if body and body[-1][0] == 'b' else ''
    if to not in doors:
        refuse('%s does not end in a door of Laser: %s' % (name, body))
    want = [('mov', 'w%d, w%d' % (i, i)) for i, one in enumerate(doors[to]) if 'size_t' in one]
    if sorted(body[:-1]) != want:
        refuse('%s does more, or less, than to clear the upper halves of its lengths: %s' % (name, body))
print('The C has no helper that takes an address and no assembly. The library has no trap, nothing that can change, calls '
      'nothing but what a stop needs%s, and its doors only make the lengths wide.'
      % (' and ' + ' '.join(sorted(wanted & {'_memcpy', '_memmove', '_memset', '_bzero'})) if len(wanted) > 4 else ''))
