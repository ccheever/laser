"""Read actual motion operands and quiet-interval requests before the K comparison."""
from pathlib import Path
import base64
import json
import struct
import subprocess
import os
import harness as h
import replay_cases as turns
import replay

INPUT = Path('../input')
TAGS = '''let (tag, amount) = match motion {
            ScrollMotion::Start => (0, 0.0_f64),
            ScrollMotion::End => (1, 0.0),
            ScrollMotion::By(by) => (2, by),
            ScrollMotion::Offset(at) => (3, at),
        };'''


def section(path, func):
    text = (INPUT/path).read_text()
    start = text.index('@export_abi\npub fn '+func+'(')
    return text[start:text.index('\n\n',start)].replace('pub fn ', 'fn ', 1)+'\n'


def kernel():
    return section('input_scroll.lsrk','ce_input_motion')+section('input.lsrk','ce_scroll_quiet_interval')


def install(adapted):
    src = h.tree/h.package/'src'
    stock = h.rust/h.package/'src'
    text = (stock/'input_scroll.rs').read_text()
    a = text.index('let apply = |old, max| match motion')
    b = text.index('        if const',a)
    if adapted:
        code = TAGS+'''
        let apply = |old, max| ce_bindings::ce_input_motion(tag, amount, old, max).unwrap();
'''
    else:
        original = text[a:b].replace('let apply = |old, max|','let result: f64 =')
        code = TAGS+'''
        let apply = |old: f64, max: f64| {
            '''+original+'''
            crate::ce_sample([tag, amount.to_bits(), old.to_bits(), max.to_bits(), result.to_bits()]);
            result
        };
'''
    (src/'input_scroll.rs').write_text(text[:a]+code+text[b:])
    text = (stock/'input.rs').read_text()
    a = text.index('        if !matches!(', text.index('pub fn scroll_quiet_interval('))
    b = text.index('        Some((f64::NEG_INFINITY',a)
    if adapted:
        code = '''
        let scroll = matches!(self.view.sites.site(session.core(),id),Some((Kind::Scroll,_)));
        let handler = scroll && session.handler(id,exact_plan::EventKind::Scroll).is_some();
        let windows = SELECT & exact_core_plan::WINDOWS != 0;
        let position = scroll && !handler && windows && session.window_position(id).is_some();
        match ce_bindings::ce_scroll_quiet_interval(scroll,handler,windows,position).unwrap() {
            0 => return None,
            1 => return session.window_quiet_interval(id),
            2 => {},
            other => panic!("invalid interval request {other}"),
        }
'''
    else:
        code = text[a:b]
        assert code.count('return None;')==2
        code = code.replace('return None;', 'crate::ce_sample([4,0,0,0,0]); return None;',1)
        code = code.replace('            return None;', '            crate::ce_sample([4,1,1,0,0]); return None;')
        code = code.replace('return session.window_quiet_interval(id);',
                            'crate::ce_sample([4,1,0,3,1]); return session.window_quiet_interval(id);')
        code += '        crate::ce_sample([4,1,0,(SELECT & exact_core_plan::WINDOWS != 0) as u64,2]);\n'
    (src/'input.rs').write_text(text[:a]+code+text[b:])
    if not adapted:
        with (src/'lib.rs').open('a') as lib:
            lib.write('''
fn ce_sample(items: [u64;5]) {
    use std::io::Write;
    TAPE.with(|out| {
        let mut writer=out.borrow_mut();
        writer.write_all(&0u32.to_le_bytes()).unwrap();
        for n in items { writer.write_all(&n.to_le_bytes()).unwrap(); }
    });
}
''')


def split(raw):
    stream = bytearray()
    inputs = []
    pos = 0
    while pos < len(raw):
        header, = struct.unpack_from('<I',raw,pos)
        pos += 4
        if header:
            stream += struct.pack('<I',header)
        else:
            inputs.append(struct.unpack_from('<5Q',raw,pos))
            pos += 40
    assert pos == len(raw)
    return stream,inputs


def verify(path):
    code = Path('oracle/measure.lsrk').read_text()
    n = 0
    motions = [0]*5
    for line in path.read_text().splitlines():
        case,rows=json.loads(line)
        for row in rows:
            motions[row[0]]+=1
        for start in range(0,len(rows),256):
            seq=b''.join(struct.pack('<5Q',*r) for r in rows[start:start+256])
            data='b"'+''.join('\\x%02x'%i for i in seq)+'"'
            code+=f'\n@export_abi\nfn test_ce_motion_{n}() -> bool:\n\treturn ce_check_scroll({data})\n'
            n+=1
    assert n and motions[4] and sum(motions[:4]),motions
    src=kernel()
    mutant=src.replace('return amount','return old')
    result=replay.verify(h.work,'motions',src,code,n,mutant,'retain old offset')
    path=h.work/'motions.lsrk'
    assert src.count('if windows and position: return 1')==1
    try:
        path.write_text(src.replace('if windows and position: return 1','if windows and position: return 2')+code)
        cmd=[os.environ['LASER'],'test',path.name,'--json','--native-timeout-ms','3600000']
        neg=subprocess.run(cmd,cwd=h.work,capture_output=True,text=True)
        checks=json.loads(neg.stdout)
        assert neg.returncode==1 and not checks['ok'] and checks['failed']>0
        assert [(e['path'],e['status']) for e in checks['entries']]==[(path.name,'complete')]
        result['unbounded_failures']=checks['failed']
        result['commands'].append('replace quiet window with unbounded interval')
    finally:
        path.write_text(src+code)
    result['counts']=dict(zip(['start','end','by','offset','quiet'],motions))
    return result


def harvest(configs):
    turns_out = h.work/'turns.jsonl'
    scroll_out = h.work/'scroll.jsonl'
    roster = {}
    with turns_out.open('w') as calls, scroll_out.open('w') as scroll:
        for config,names in configs.items():
            root=h.work/(config+'-inputs')
            observed={path.name for path in root.iterdir()}
            assert observed==set(names),(config,observed^set(names))
            for name in sorted(names):
                case=config+'/'+name
                data,samples=split((root/name).read_bytes())
                table={}
                order=bytes(table.setdefault(row,len(table)) for row, in struct.iter_unpack('<I',data))
                assert order,case
                calls.write(json.dumps([case,list(table),base64.b64encode(order).decode('ascii')])+'\n')
                if samples:
                    scroll.write(json.dumps([case,samples])+'\n')
                roster[case]=dict(target=names[name],dispatch=len(order),scroll=len(samples))
    return turns_out,scroll_out,roster
