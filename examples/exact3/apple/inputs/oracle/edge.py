from pathlib import Path
import re, worker

def prepare(tree,root):
    src=tree/'apple/inputs'
    cap=(src/'captured.rs').read_text()
    protocol=(tree/'model/src/protocol.rs').read_text()
    verdicts=re.search(r'verdicts! \{(.*?)\}',protocol,re.S)[1].strip().strip(',')
    code='#[derive(Copy,Clone,Debug,PartialEq)] enum Verdict {'+verdicts+'}\n'
    code+='impl Verdict {const ALL:&\'static [Self]=&['+','.join('Self::'+v.strip() for v in verdicts.split(','))+'];}\n'
    enums=(tree/'kernel/schema/src/enums.rs').read_text()
    code+="#[derive(PartialEq)] "
    code+=re.search(r'pub enum DialogAction \{.*?\n\}',enums,re.S)[0]+'\n'
    for name in ('run_recorded','run_captured','drain','run_wake','deliver_dialog_commands'):
        code+=re.search('pub fn '+name+r'\b.*?\n\}',cap,re.S)[0]+'\n'
    code+=worker.prepare(src,root)
    (root/'private.rs').write_text(code)
    (root/'edge.rs').write_text(Path('oracle/edge.rs').read_text())

def replay():
    lines=Path('oracle/edge.tsv').read_text().splitlines()
    tests=[worker.keys([s for s in lines if s.startswith('key ')])]
    for line in dict.fromkeys(Path('oracle/edge.tsv').read_text().splitlines()):
        kind,*a=line.split()
        body=[]
        if kind=='drain':
            v,req,ran,n=a
            body=[f'let step=ai_turn(verdict: {v}, draining: true)',f'return step=={req} and ai_recorded(before: 0, after: 1)=={ran} and (step==3)=={str(n=="2").lower()}']
        elif kind=='turn':
            after,recorded,settles=a
            body=[f'let settle=ai_recorded(before: 0, after: {after})',f'return settle=={recorded} and settle=={str(settles=="1").lower()}']
        elif kind=='wake':
            v,posting,record,ok,ran,settles=a
            post=v if posting=='true' else 1
            body=[f'var step=ai_wake(verdict: {post}, posting: true)','let run=step==3',
                  f'if run: step=ai_wake(verdict: {v}, posting: false)',
                  f'return run=={ran} and run=={str(settles=="1").lower()} and step=={record} and (step!=0)=={ok}']
        elif kind=='dialog':
            x,y,ok,a,b=a
            body=['var actions: FixedArray[u32,2]=fixed_new()','var modal: FixedArray[u8,2]=fixed_new()',
                  f'actions[0]={x}',f'actions[1]={y}','modal[0]=7','modal[1]=7',
                  'let ok=ai_dialog(actions: actions.as_slice(), edit modal: modal.as_mut_slice())',
                  f'return ok=={ok} and modal[0]=={a} and modal[1]=={b}']
        elif kind=='key': continue
        else: worker.replay(kind,a,body)
        tests.append(f'pub fn test_ai_{kind}_{len(tests)}() -> bool:\n\tfacets fuel\n\t'+'\n\t'.join(body)+'\n')
    return ''.join(tests)
