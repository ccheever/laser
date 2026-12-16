from pathlib import Path
import json

def tests():
    code='\n'+Path('oracle/requests.lsrk').read_text()
    template=Path('oracle/regressions.lsrk').read_text().split('pub fn test_at_writer_loan()')[1].split('\n\n')[0]
    # Reuse the exact writer storage boundary cases for the composed entry.
    lines=template.replace('at_capture_writer(','at_capture_select_writer(').replace(
        'edit seen:', 'standalone: true, edit seen:')
    extra=next(line for line in lines.splitlines() if '!=1: return false' in line)
    code+='\npub fn test_at_composed_writer()'+lines.replace(extra,extra+'\n'+extra.replace('standalone: true','standalone: false').replace('!=1:', '!=5:'))+'\n'
    slots=['','$root','$build','$module','$sdk','$triple','$flags']
    for k,line in enumerate(dict.fromkeys(Path('oracle/attach.tsv').read_text().splitlines())):
        op,previous,reuse,step,recipe=line.split('\t')
        if op!='98':continue
        commands=json.loads(recipe).splitlines()
        step=int(json.loads(step))
        if step==2:commands=['$build/'+commands[0]]
        split=commands.index('$link') if '$link' in commands else len(commands)
        for j,base in enumerate(('x','x/','')):
            expected=''
            for word in commands:
                if word=='$link':continue
                slot=slots.index(word.split('/')[0]) if word.startswith('$') else 0
                text=word[len(slots[slot]):]
                if slot and base!='x':text=text.removeprefix('/')
                expected+=str(slot)+text+'\n'
            code+=f'\npub fn test_at_request_{k}_{j}() -> bool:\n\tfacets fuel\n'
            code+=f'\treturn at_request_case(previous: {previous}, reuse: {str(bool(int(reuse))).lower()}, base: b"{base}", step: {step}, split: {split}, expected: b{json.dumps(expected)})\n'
    return code
