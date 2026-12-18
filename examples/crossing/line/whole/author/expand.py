"""Reproduce the two instruction sequences in whole-procedure K syntax."""
from pathlib import Path
import re
asm = Path('asm.S').read_text()
fit, hit = asm.split('_gold_fit:\n')[1].split('_gold_hit:\n')
fit = fit.split("// x0:w1 line,")[0]
def render(name, code, x, v):
    kills = [f'x{i}' for i in x] + [f'v{i}' for i in v] + ['nzcv']
    lines = [f'machine arm64 {name} abi align 32:', '\tclobber ' + ', '.join(kills), '\tentry:']
    def ins(inst):
        lines.append('\t\t' + inst)
    def label(name):
        lines.append('\t' + name + ':')
    for raw in code.splitlines():
        s = raw.strip()
        if not s:
            continue
        if s == '.p2align 5':
            ins('align 32')
        elif s == 'REPEAT':
            for k in range(19, 2, -1):
                label(f'Lstep{k}')
                delta = 4 << k
                offset = f'#{delta}' if delta < 4096 else f'#{delta // 4096}, lsl #12'
                ins('add x7, x0, ' + offset)
                ins('ldur w8, [x7, #-4]' if k > 12 else f'ldr w8, [x0, #{delta-4}]')
                ins('cmp w8, w3')
                ins('csel x0, x7, x0, ls')
        elif s == 'br x10':
            dst = [f'Lstep{k}' for k in range(19, 2, -1)] + ['Lfound']
            ins('br x10, ' + ', '.join(dst))
        elif s.endswith(':') and not s.startswith('//'):
            label(s[:-1])
        else:
            ins(s.replace('Lfound-(28*16)', 'Lfound-448'))
    if name == 'fit':
        ins('align 32')
    Path(name+'.lsrm').write_text('\n'.join(lines)+'\n')
render('fit',fit,[0,1,3,4,*range(7,17)],[*range(8),16,17,28,29,31])
render('hit',re.sub(r'\.irp.*?\.endr','REPEAT',hit,flags=re.S),[0,2,5,6,7,8,10],[0,1,2])
# Independent control. Move the two broadcast values into unused caller-saved lanes.
control = Path('fit.lsrm').read_text().replace('v28','v18').replace('v29','v19')
Path('fit-registers.lsrm').write_text(control)
