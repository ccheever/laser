"""Run kmutate inside the copied tree. Reuse the normal committed-vector decoders."""
from pathlib import Path as P
import os, re, struct, subprocess, sys, tempfile
import inputs

name = sys.argv[1]
modules = {
    'arrive': ('arrive', 'encodings|bound|open', 'arrival'),
    'examples': ('examples', 'walk|key|level|level_limit|pending', 'staging_space|example'),
    'lib': ('vendor/game/core/views/pixels vendor/game/core/vendor/game/data/text settings lib', 'pixels|withcontent', 'size'),
    'views': ('vendor/game/core/views/pixels vendor/game/core/vendor/game/data/text settings lib views', 'safe', 'view'),
    'reload': ('vendor/game/core/vendor/game/data/text vendor/game/core/looks/name_work publications reload', 'kept|reconcile', 'reload'),
    'refusal': ('vendor/game/core/vendor/game/data/text refusal', 'refusal', 'error_utf8|message_space'),
    'colours': ('vendor/game/data/types vendor/game/core/vendor/game/data/text vendor/game/data/digest vendor/game/data/index vendor/base/snapshot/006/fields vendor/base/snapshot/006/number report colours', 'colours', 'colour'),
    'devices': ('devices vendor/base/libm/remainder travel', 'units|hostpad', 'unused'),
    'report': ('report', 'paint|edge', 'paint_space'),
    'advance': ('clock advance', 'advance|split', 'invalid_request'),
    'clock': ('clock', 'clock_can_live', 'dormant_clock'),
    'seed': ('seed keys', 'seeded', 'disabled_faults'),
    'deliver': ('deliver tape', 'queue|delivery', 'lost_window|delivery'),
    'publications': ('vendor/game/core/vendor/game/data/text vendor/game/core/looks/name_work publications', 'publication|history|changed', 'publication'),
    'origin': ('origin', 'splitblob|content', 'origin'),
    'tape': ('tape deliver', 'queue|retry|commit|attach|detach', 'tape'),
    'live': ('clock live', 'draw_request', 'live'),
    'work': ('work', 'work', 'reader_capacity'),
    'data': ('vendor/game/core/vendor/game/data/text vendor/game/data/types vendor/game/data/digest data held deliver', 'axis|resume|control|binding|raw|same|query', 'sparse|binding'),
    'held': ('held', 'hold|take', 'sparse'),
    'travel': ('devices vendor/base/libm/remainder travel', 'units|travel|wheel|blend|source|drive', 'no_sum_space|wheel'),
    'settings': ('vendor/game/core/vendor/game/data/text settings', 'settings|volume|restore|no_capacity|binding_failure', 'restore|settings'),
    'keys': ('keys seed', 'keys|key_request', 'disabled_faults|key_guard'),
    'hosted': ('hosted', 'supported|rebuild|rebuild_trace|reopen', 'rebuild'),
}
order, match, guards = modules[name]
if name=='held':
    order+=' vendor/game/core/vendor/game/data/text vendor/game/data/types vendor/game/data/digest data deliver'
from sources import joined
code = joined([x+'.lsrk' for x in ('types '+order).split()])+'\n'
data = P('oracle/inputs.txt').read_text()
def select(src, pattern):
    return ''.join(t for t in re.split('(?=pub fn test_gs_)',src)
                   if re.match(r'pub fn test_gs_(?:policy_)?('+pattern+r')(?:_|\()',t))

if name=='clock':
    traces=[]
    for row in P('oracle/clock.csv').read_text().splitlines():
        op,arg,n,p,seed,hz,rest,period,until=map(int,row.split(','))
        if op==0:traces.append(bytearray())
        traces[-1]+=struct.pack('<IQQIIBBxxII',op,arg,n,p,hz,seed,rest,period,until)
    code+=P('oracle/clock.lsrk').read_text()+'\n'
    for i,case in enumerate(traces):
        literal=''.join('\\x%02x'%b for b in case)
        code+=f'pub fn test_gs_trace_{i}() -> bool:\n\treturn gs_replay_clock(b"{literal}")\n'
if name=='seed':
    code+=P('oracle/seed.lsrk').read_text()+'\n'
if name=='advance':
    code+=P('oracle/advance.lsrk').read_text().split('pub fn test_gs_')[0]
if name=='settings':
    code+=P('oracle/settings.lsrk').read_text().split('pub fn test_gs_')[0]
relevant='\n'.join(line for line in data.splitlines() if re.match('(?:check )?('+match+') ',line))
assert relevant
def check(program):
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as temp:
        k=P(temp)/'check.lsrk'
        k.write_text(program)
        subprocess.run([os.environ['LASER'],'test',k],check=True,env={**os.environ,'TMPDIR':temp})

private=P('oracle/guards.lsrk').read_text()
programs=[]
if name=='settings':
    # An inclusive binary search can both overread and loop forever.
    # Run the empty loan in isolation before any nonempty searches.
    programs.append(code+select(private,'settings_empty_slot'))
programs.append(code+select(inputs.replay(relevant),match)+select(private,guards))
if '--hash' in sys.argv:
    # What a recorded sweep was computed on: every program this command
    # tests (the K file, the K it joins, its vectors and guards) and the pin.
    import hashlib
    pin=os.environ.get('K_PIN') or os.environ['LASER_PIN']
    print(hashlib.sha256('\0'.join(programs+[pin]).encode()).hexdigest())
    sys.exit(0)
for program in programs:
    check(program)
