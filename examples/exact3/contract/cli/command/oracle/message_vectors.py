"""CLI help from the stock binary, report fragments and stream boundaries."""
from pathlib import Path
import json
from verify_vectors import literal

def generate(g):
    w=g.work
    tests=[Path(__file__).with_name('messages.in').read_text()]
    names=['','build','check','preflight','migrate','symbols','sources','fmt','test','lean','verify','vocab','previews','why','gallery','forma','types','rust']
    for i,name in enumerate(names):
        if i in (4,11,15):continue
        command=[g.target/'release/contract',*([name] if name else []),'--help']
        answer=g.run(2,'usage_'+str(i),command,EXACT_ROOT=str(g.rust))
        assert answer.startswith('usage:')
        tests.append(f'pub fn test_cli_help_{i}() -> bool:\n\treturn cli_usage_compare(id: {i},expected: {literal(answer.encode())})\n')
    src=(g.rust/'contract/cli/src/main.rs').read_text()
    stale=src[src.index('let stale = contract::CompileError'):src.index('eprintln!("{stale}")')]
    code=Path(__file__).with_name('messages.rs').read_text().replace('STALE_WARNING',stale)
    (w/'messages.rs').write_text(code)
    args=(w/'dev.args').read_text().splitlines()
    args[2]='messages.rs'
    args[4]='messages-ref'
    (w/'messages.args').write_text('\n'.join(args)+'\n')
    g.run(2,'compile_messages',['rustc','@messages.args'])
    output=g.run(2,'message_lines',['./messages-ref'])
    for line in output.splitlines():
        key,args,values,text=json.loads(line)
        slots=', '.join(f'{name}: {literal(val.encode())}' for name,val in zip('abcd',args))
        start=f'pub fn test_cli_message_{len(tests)}() -> bool:\n\tvar vals: FixedArray[u64,7]=fixed_new()\n'
        for i,v in enumerate(values):start+=f'\tvals[{i}]={v}\n'
        tests.append(start+f'\treturn cli_message_compare(kind: {key},{slots},expected: {literal(text.encode())},values: vals.as_slice().take({len(values)}))\n')
    (w/'messages_test.lsrk').write_text('\n'.join(tests))
