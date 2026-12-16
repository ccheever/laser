"""Private state, operation order, host failures and stale completions."""
from pathlib import Path
from verify_vectors import literal

def prepare(rust,work):
    text=(rust/'contract/cli/src/main.rs').read_text()
    paired=text[text.index('                let test = std::path::Path'):text.index('                let app = if app.is_file()')]
    source='use std::io::BufRead;\nfn main(){ for row in std::io::stdin().lock().lines(){let input=&row.unwrap();\n'
    source+=paired+'println!("{}\\t{}", app.display(),paired.display());}}\n'
    (work/'paired.rs').write_text(source)
    (work/'paired.bin').write_text('\n'.join(['a.test.contract','dir.test.contract/foo.test.contract','app.contract','日.test.contract','foo.test.contract.test.contract','/root.test.contract','x//./a.test.contract','../a.test.contract','./a.test.contract'])+'\n')

def generate(work,paths):
    cases=[Path(__file__).with_name('main.in').read_text()]
    def test(name,expr):
        cases.append(f'pub fn test_cli_{name}_{len(cases)}() -> bool:\n\treturn {expr}\n')
    for path,line in zip((work/'paired.bin').read_text().splitlines(),paths.splitlines(),strict=True):
        for i,expected in enumerate(line.split('\t')):
            test('paired',f'cli_paired(path: {literal(path.encode())},paired: {str(bool(i)).lower()},expected: {literal(expected.encode())})')
    def case(command,steps,code=0,reply=2,same=False,pipe=False,root=True):
        args=b''.join(arg.encode()+b'\0' for arg in command.split())
        trace=[1,2 if root else 0]
        for op in steps:
            if isinstance(op,tuple):trace.extend((op[0],op[1]+1))
            else:trace.extend((op,1))
        test('command',f'cli_command_trace(args: {literal(args)},trace: {literal(bytes(trace))},same: {str(same).lower()},pipe: {str(pipe).lower()},code: {code},reply: {reply})')
    out=[(35,1),36,38]
    err=[(35,2),37,38]
    case('',err,2,101,root=False)
    case('bogus',[2]+err,2,0)
    case('--help',[2]+out,0,1)
    case('check --stdin --fix',[2]+err,2,3)
    case('--help',[2,(35,1),(36,-1)],0,1,pipe=True)
    case('--help',[2,(35,1),(36,-1)]+err,1,136)
    case('no',[2,(35,2),(37,-1)],1,0)
    for id_,name in [(1,'build'),(3,'preflight'),(4,'migrate'),(10,'verify'),(11,'vocab'),(15,'forma')]:
        case(name,[(100+id_,2)],2)
    for cmd,op in [('check a',10),('check --fix a',11),('symbols a',13),('symbols --editor a',14),('sources a',15),('fmt --uses a',16),('lean a',21),('lean --components a',22),('previews a',23),('previews a --verify',24),('why a x',25)]:
        steps=[(op,int(op in [10,11,24]))]
        if op==16:steps.append(34)
        case(cmd,steps+out,0,op)
        case(cmd,[(op,-1)]+err,1,100+op)
    for cmd,op in [('check --stdin',12),('why a x --stdin',25),('previews --stdin a',23),('previews a --stdin --verify',24),('symbols a --stdin',13),('symbols --editor a --stdin',14)]:
        steps=[3]+([4] if op in [13,14] else [])+[(op,int(op in [12,24]))]
        case(cmd,steps+out,0,op)
        case(cmd,[(3,-1)]+err,2 if op==12 else 1,3)
    case('fmt a',[5,17,6])
    case('fmt a',[5,17],same=True)
    case('fmt --check a',[5,17]+out,1,117)
    case('fmt --check a',[5,17],same=True)
    case('fmt --stdout a',[5,17]+out,0,17,same=True)
    case('fmt --uses a',[(16,1),34]+err,1,16)
    case('fmt a',[5,17,(6,-1)]+err,1,106)
    case('test a',[5,18,19]+out,0,19)
    for exists in (0,1):
        case('test a',[5,18,(19,1),(9,exists),20]+out,0,20)
        case('gallery a -o b',[(8,exists),26]+out,0,26)
    case('lean a -o out',[21,6])
    case('sources a',[(15,1)]+out,1,15)
    for name,sequence in [('types',[29,31,32]),('rust',[30,33])]:
        path=[27,28]+sequence
        case(name+' a',path+out,0,sequence[-1])
        case(name+' a -o b',path+[6]+err,0,6)
        case(name+' a',[27,28,(sequence[0],-1)]+err,1,sequence[0]+100)
        case(name+' a',[(27,1)]+err+[(28,1)]+err+sequence+out,0,sequence[-1])
    case('types a --check',[27,28,29,31,32,7]+err,0,7,same=True)
    case('types a --check',[27,28,29,31,32,7]+err,1,107)
    case('check a',[10]+err,1,10)
    case('previews a --verify',[24]+out,1,24)
    (work/'main_test.lsrk').write_text('\n'.join(cases))
