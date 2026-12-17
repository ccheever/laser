"""@ref LLP 0046.045.003#revision-after-panel-review — two closed fixtures.
Read source operands without consulting any compiler report. Demand exact
assembler bytes between linked symbols. No execution or selection authority.
"""
import ast
import json
from pathlib import Path
import re
import subprocess as sp
import sys
import tempfile
import time

if not __debug__:
    raise RuntimeError('Run with assertions enabled')

BASE=Path(__file__).resolve().parent.parent
HEAD='bind x0=base(src)|bind x1=base(dst)|bind w2=len(src'
HEADERS={
    'matrix': (HEAD+')|bind w3=len(src,8)|bind w4=mode|before_store start|'
               'preserve x2 from dispatch to tail'),
    'transpose_tiles': HEAD+',16)'
}
PERMS={
    ('.8h','1 0 3 2 5 4 7 6','0x6e600800'):('rev32',2),
    ('.4s','0 4 1 5','0x4e803800'):('zip1',3),
    ('.4s','2 6 3 7','0x4e807800'):('zip2',3),
}


def expand(text, entry):
    lines=[s.partition('//')[0].strip() for s in text.splitlines()]
    lines=list(filter(bool,lines))
    assert lines.pop(0)==f'machine arm64 {entry}:'
    for line in HEADERS[entry].split('|'):
        assert lines.pop(0)==line
    ops={}
    while lines[0].startswith('op '):
        head=re.fullmatch(r'op (\w+)\((.*)\):',lines.pop(0))
        assert head and head[1] not in ops
        params=[p.split() for p in head[2].split(', ')]
        roles={n:m for m,n in params}
        assert len(roles)==len(params) and all(m in ('in','out','edit') for m in roles.values())
        stop=lines.index('end')
        ops[head[1]]=roles,lines[:stop]
        del lines[:stop+1]
    assert lines.pop(0)=='returns w0'
    used=set()

    def call(s,outer,stack):
        _,name,actual=s.split(maxsplit=2)
        assert name in ops and name not in stack
        used.add(name)
        roles,body=ops[name]
        args=actual.split(', ')
        assert len(roles)==len(args)
        regs=[outer[a] if outer else a for a in args]
        assert len(set(regs))==len(regs) and all(re.fullmatch('v[0-7]',r) for r in regs)
        slots=dict(zip(roles,regs))
        read,written=set(),set()
        result=[]
        for line in body:
            if line.startswith('use '):
                words,inputs,outputs=call(line,slots,stack+[name])
                result.extend(words)
            else:
                if line.startswith('perm '):
                    m=re.fullmatch(r'perm (.+), \[([0-9 ]+)\], #(0x[0-9a-f]+)',line)
                    assert m
                    parts=m[1].split(', ')
                    width='.'+parts[0].split('.')[1]
                    op,count=PERMS[width,m[2],m[3]]
                    assert len(parts)==count
                else:
                    op,rest=line.split(' ',1)
                    parts=rest.split(', ')
                    assert op in ('shadd','shsub') and len(parts)==3
                    width='.8h'
                fields=[x.split('.')[0] for x in parts]
                assert all(p==f+width for p,f in zip(parts,fields))
                outputs={slots[fields[0]]}
                inputs={slots[f] for f in fields[1:]}
                result.append(op+' '+', '.join(slots[f]+width for f in fields))
            read.update(inputs-written)
            written.update(outputs)
        assert read=={slots[f] for f,m in roles.items() if m!='out'}
        assert written=={slots[f] for f,m in roles.items() if m!='in'}
        return result,read,written

    labels=set()
    targets=set()
    words=[]
    for line in lines:
        if line.endswith(':'):
            label=line[:-1]
            assert re.fullmatch('[a-z]+',label) and label not in labels
            labels.add(label)
        elif line.startswith('use '):
            words.extend(call(line,{},[])[0])
            continue
        else:
            op=line.split()[0]
            if op in ('cbz','cbnz','b','b.ne'):
                targets.add(line.split()[-1])
            else:
                assert op in 'lsr mov and ldp stp subs add ldr eor str st2 ret'.split()
            # One literal Arm instruction. LLVM checks the operands.
            assert re.fullmatch(r'[a-z0-9 ,.#{}\[\]]+',line)
        words.append(line)
    if entry=='matrix':
        assert {'dispatch','tail'}<=labels and words.index('dispatch:')<words.index('tail:')
    assert targets<=labels and used==ops.keys() and words[0]=='start:' and words[-1]=='ret'
    return '\n'.join(words)+'\n'


def output(*args):
    return sp.check_output(args,text=True)


def assemble(d,source,entry):
    sp.run(['llvm-mc','-triple=aarch64','-filetype=obj','-o',d/'ref.o'],
           input=expand(source,entry),text=True,check=True)
    sp.run(['llvm-objcopy','--only-section=.text','-O','binary',d/'ref.o',d/'ref'],check=True)
    return (d/'ref').read_bytes()


def linked(d):
    image=d/'trial.dylib'
    sp.run(['clang','-dynamiclib',d/'body.s',d/'stop.c','-o',image],check=True)
    symbols={}
    for line in output('nm','-n',image).splitlines():
        if line.endswith((' _trial_begin',' _trial_end',' _laser_trial')):
            addr,kind,name=line.split()
            assert name not in symbols and kind=='T'
            symbols[name]=int(addr,16)
    lo,hi=symbols['_trial_begin'],symbols['_trial_end']
    assert lo==symbols['_laser_trial'] and lo<hi and (hi-lo)%4==0
    raw={}
    for line in output('otool','-t',image).splitlines()[2:]:
        addr,*words=line.split()
        for i,word in enumerate(words):
            raw[int(addr,16)+4*i]=int(word,16)
    def clean(insn):
        return insn.partition(';')[0].partition('<')[0].split()
    dump={int(a,16):(int(b,16),clean(inst)) for a,b,inst in re.findall(
        r'^[ \t]*([a-f0-9]+): ([a-f0-9]{8})[ \t]+(.+)$',output('llvm-objdump','-d',image),re.M)}
    vendor={int(a,16):clean(inst) for a,inst in re.findall(
        r'^([a-f0-9]{16})[ \t]+(.+)$',output('otool','-tv',image),re.M)}
    offsets=range(lo,hi,4)
    for i in offsets:
        assert dump[i]==(raw[i],vendor[i]), (i,dump[i],vendor[i])
    return b''.join(raw[i].to_bytes(4,'little') for i in offsets)


def compare(expect,actual):
    if expect!=actual:
        raise ValueError('linked bytes differ from authored operands')


def trial(d,laser,render,folder,variant,text,wrong=False):
    tile=folder.name=='tile'
    entry,caller=('transpose_tiles','transpose') if tile else ('matrix','shape')
    src=folder/(folder.name+'.lsrk')
    listing=d/'input.lsrm'
    listing.write_text(text)
    cases=d/'cases'
    cases.write_text(output(sys.executable,'-B',folder/('oracle.py' if tile else 'cases.py')))
    query=json.loads(output(laser,'query','region',src,listing,'--strict','--json'))
    producer=b''.join(int(i['word'],16).to_bytes(4,'little') for i in query['code'])
    digest=sp.check_output([d/'digest'],input=producer).decode().strip()
    sp.run([render,src,listing,digest,caller],cwd=d,check=True)
    start=time.monotonic()
    expected=assemble(d,text,entry)
    actual=linked(d)
    assert producer==actual
    compare(expected,actual)
    ms=round(1000*(time.monotonic()-start))
    replay=sp.run([laser,'test-region',src,listing,'--replay',cases,'--exact-body',
                   '--caller',caller,'--json'],capture_output=True,text=True)
    result=json.loads(replay.stdout or replay.stderr)
    if wrong:
        assert not result['passed'] and 'dst[0]' in result['error']
    else:
        assert replay.returncode==0 and result['passed'] and result['direct_site_checked']
        assert result['direct_leaf_blake3']==digest and result['cases']==(73 if tile else 128)
        assert not result['selectable'] and result['test_only']
    print(variant,len(actual)//4,digest,ms,'ms',result['passed'],result.get('steps'),flush=True)
    return expected,actual


def corrupt(d,expected):
    # Keep source, query, and portable code fixed. After rendering, switch
    # the first exchange to read v1 and patch the producer's expected word.
    # Arm Rn occupies bits 9:5. No edited bytes are executed.
    path=d/'body.s'
    original=path.read_text()
    before='rev32 v2.8h, v0.8h'
    assert original.count(before)==2
    path.write_text(original.replace(before,'rev32 v2.8h, v1.8h',1))
    words=ast.literal_eval((d/'expected.rs').read_text()[1:])
    pos=words.index(0x6e600802)
    words[pos]|=1<<5
    (d/'expected.rs').write_text('&'+str(words))
    changed=linked(d)
    assert changed==b''.join(v.to_bytes(4,'little') for v in words)
    try:
        compare(expected,changed)
    except ValueError:
        print('rejected producer-only mutation, fixed source')
    else:
        raise AssertionError('missed producer mutation')


def common(source):
    return source[:source.index('    cbnz x4, center')]+"""  both:
    ldp q0, q1, [x0], #32
    use channels v2, v3, v0, v1
    cbnz x4, center
    use mean v2, v0
    use mean v3, v1
    b store
  center:
    use difference v2, v0
    use difference v3, v1
  store:
    use mean v2, v0
    use mean v3, v1
    stp q2, q3, [x1], #32
    subs x3, x3, #1
    b.ne both
"""+source[source.index('  tail:'):]


def run(d,laser,render):
    sp.run(['rustc','--edition=2024','-O',BASE/'programs/digest.rs','-o',d/'digest'],check=True)
    (d/'stop.c').write_text('void laser_mismatch(void) { __builtin_trap(); }\n')
    stereo=BASE/'stereo'
    source=(stereo/'stages.lsrm').read_text()
    for a,b in [('dispatch:','renamed:'),('edit d','out d'),('out a','in a'),('x.8h','x.4s'),('shadd','bad'),
                ('0x6e600800','0x6e600801'),('v2, v3','v2, v2'),('x2 from','x3 from')]:
        try:
            expand(source.replace(a,b,1),'matrix')
        except (AssertionError,KeyError):
            continue
        raise AssertionError(a)
    expected,_=trial(d,laser,render,stereo,'stages',source)
    corrupt(d,expected)
    # Separately make a source change consistent everywhere. Placement
    # must now pass but the independent output check must reject it.
    swapped=source.replace('v2, v3, v0, v1','v2, v3, v1, v0',1)
    _,swapped_bytes=trial(d,laser,render,stereo,'swapped',swapped,True)
    try:
        compare(expected,swapped_bytes)
    except ValueError:
        print('rejected coordinated substitution at fixed intent')
    else:
        raise AssertionError('missed substitution')
    renamed=re.sub(r'\b([vq])([23])\b',lambda m:m[1]+str(int(m[2])+4),source)
    _,moved=trial(d,laser,render,stereo,'renamed',renamed)
    assert moved!=expected
    joined=common(source)
    trial(d,laser,render,stereo,'joined',joined)
    tile=BASE/'tile'
    trial(d,laser,render,tile,'packed',(tile/'packed.lsrm').read_text())


if __name__=='__main__':
    with tempfile.TemporaryDirectory() as path:
        run(Path(path),*[Path(p).resolve() for p in sys.argv[1:]])
