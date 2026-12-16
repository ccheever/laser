"""Replay the command transcripts and the guard's public return values."""
from replay import lit
import shutil


def compare(run, work, oracle):
    src=(run.tree/'cli/src/ops/dev/terminal.rs').read_text()
    (work/'orig_terminal.rs').write_text(src[src.index('use std::io::IsTerminal;'):])
    shutil.copy(oracle/'terminal_cases.rs',work)
    shutil.copy(oracle/'adapter/terminal.rs',work/'ad_terminal.rs')
    run.run('rustc','--edition=2021','-O','-Cpanic=abort','-L','.','-lstatic=manual','terminal_cases.rs','-o','terminal_cases')
    assert run.run(work/'terminal_cases')==(oracle/'terminal.txt').read_text()
    return (729+15)*3*6


def replay(oracle):
    tests=r'''
fn xd_script(words: Slice[u8]) -> bool:
    var st: FixedArray[u32,4]=fixed_new()
    var hook: FixedArray[u32,4]=fixed_new()
    for j in 0..<words.len/5:
        let i=j*5
        let task=as_u32(words[i])
        let op=as_u32(words[i+1])
        let ok=words[i+2]!=0
        let yes=words[i+3]!=0
        let expected=as_u32(words[i+4])
        if op==99:
            if xcli_raw(st: st.as_slice())!=(expected!=0): return false
        else if task==3:
            if xcli_terminal(task:,op:,unix: true,ok:,yes:,edit st: hook.as_mut_slice())!=expected: return false
        else if xcli_terminal(task:,op:,unix: true,ok:,yes:,edit st: st.as_mut_slice())!=expected: return false
    return not xcli_raw(st: st.as_slice()) and st[0]==0

fn xd_message(op: u32,ok,yes: bool,s,expected: Slice[u8]) -> bool:
    var d: FixedArray[u8,128]=fixed_new()
    let n=xcli_term_text(op:,ok:,yes:,s:,edit d: d.as_mut_slice())
    return n==as_i64(expected.len) and d.as_slice().eq_at(0,expected)

fn xd_argv(op: u32,s: Slice[u8]) -> bool:
    var d: FixedArray[u8,64]=fixed_new()
    return xcli_term_args(op:,edit d: d.as_mut_slice())==as_i64(s.len) and d.as_slice().eq_at(0,s)
'''.replace('    ','\t')
    for i,line in enumerate((oracle/'terminal.txt').read_text().splitlines()):
        f,fail,how,events=line.split(' ',3)
        flags,fail,how=map(int,(f,fail,how))
        events=events.split('|')
        assert events.pop()=='end'
        words=[]
        def call(task,ops,answer=10):
            nonlocal fail
            op=0
            for expected in [*ops,answer]:
                ok=yes=True
                if op in (1,2,8,9):
                    yes=bool(flags & {1:1,2:2,8:4,9:8}[op])
                if op in (3,4,5):
                    ok=fail%3!=2
                    yes=fail%3!=1
                    fail//=3
                words.extend((task,op,ok,yes,expected))
                op=expected
        def until(prefix):
            ops=[]
            while not events[0].startswith(prefix):
                ops.append(int(events.pop(0).split(':')[0]))
            return ops,events.pop(0)
        def raw(v):
            words.extend((0,99,0,0,v=='raw=true'))
        ops,r=until('tty=')
        call(4,ops,12 if r=='tty=true' else 13)
        ops,r=until(('raw=','err='))
        error=r.startswith('err=')
        call(0,ops,11 if error else 10)
        if not error:
            raw(r)
            hook=6 in ops
            if how:
                ops,r=until('raw=')
                call(1,ops)
                raw(r)
                ops,_=until('previous')
                if hook:call(3,ops)
                else:assert not ops
            if how==2:
                ops,r=until('raw=')
                call(2,ops)
                raw(r)
                call(2,[])
                assert events.pop(0)=='7'
                call(1,[7])
            ops,_=until('previous')
            call(2,ops[:-1] if hook else ops)
            if hook:call(3,ops[-1:])
        assert not events
        tests+=f'pub fn test_xcli_term_{i}() -> bool:\n\treturn xd_script(words: {lit(words)})\n'
    for i,(op,ok,yes,src,expected) in enumerate([
        (3,True,True,b' \xe2\x80\x83o \xff\xe2\x82 \n','o ��'),
        (3,True,False,b' ! mode \n','stty -g failed: ! mode'),
        (3,False,True,' á: OS error ','cannot read terminal state with stty:  á: OS error '),
        (4,True,False,'','stty failed to configure interactive mode'),
        (4,False,True,'é','cannot enter raw terminal mode: é'),
        (3,True,True,'\u2003à\u00a0','à'),(3,True,True,b'z\xe2\x82','z�')]):
        tests+=f'pub fn test_xcli_term_text_{i}() -> bool:\n\treturn xd_message(op: {op},ok: {str(ok).lower()},yes: {str(yes).lower()},s: {lit(src)},expected: {lit(expected)})\n'
    for op,s in [(3,'stty\0-g'),(4,'stty\0-icanon\0-echo\0-isig\0min\0000\0time\0001'),(5,'stty'),(8,'CI'),(9,'EXACT_NON_INTERACTIVE')]:
        tests+=f'pub fn test_xcli_term_args_{op}() -> bool:\n\treturn xd_argv(op: {op},s: {lit(s)})\n'
    return tests


def mutations(run,batch,body,tests):
    seeds=[
        ('stdin','op==1 and yes','op==1 and not yes','0'),
        ('ci','op==8 and not yes','op==8 and yes','9'),
        ('saved','st[1]=1','st[1]=0','9'),
        ('panic','if unix: next=5','if not unix: next=5','9'),
        ('suspend','if task==1: next=7','if task==1: next=10','10'),
        ('resume','op==7 and st[1]!=0','op==7 and st[1]==0','10'),
        ('restore','else if st[1]!=0:\n\t\t\tst[1]=0','else if st[1]!=0:\n\t\t\tst[1]=1','11'),
        ('read','if ok and yes:', 'if ok or yes:', '12'),
        ('cleanup','st[3]=1','st[3]=0','18'),
        ('signal','-isig','+isig','args_4'),
        ('trim','p=end','p=start','text_5'),
        ('truncated','if bad==0: break','if false: break','text_6'),
        ('lossy',r'\xef\xbf\xbd',r'\xef\xbf\xbe','text_0'),
        ('failure','stty -g failed','stty -g error','text_1')]
    return batch.refuse(run,body,tests,['terminal'],[(a,b,c,'term_'+d) for a,b,c,d in seeds],4,'dev')
