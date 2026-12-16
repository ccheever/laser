"""Stop the pin's argument parsers at the first I/O operation."""
from pathlib import Path
import json,re,random
from verify_vectors import literal

def prepare(rust,work):
    src=(rust/'contract/cli/src/main.rs').read_text()
    names=re.findall(r'^        Some\("([a-z]+)"\) =>',src,re.M)
    assert len(names)==17
    code=[Path(__file__).with_name('dispatch.rs').read_text(),f'const NAMES:[&str;17]={json.dumps(names)};']
    def grab(name,end,body):
        a=src.index('fn '+name+'(')
        code.append(src[a:src.index(end,a)]+body+'\n}\n')
    grab('previews_cmd','    let path = std::path::Path::new(path_str);',
         'emit(Some(path_str),filter.as_deref(),None,stdin as u32+2*json_flag as u32+8*verify as u32)')
    grab('why_cmd','    let stdin_buf = if stdin','emit(Some(path_str),Some(query),None,stdin as u32)')
    grab('gallery','    let input = std::path::Path','emit(Some(input),None,Some(out),0)')
    grab('symbols','    let path = std::path::Path','emit(Some(&input),name,None,stdin+16*editor)')
    grab('sources','    let graph =','emit(Some(input),None,None,0)')
    grab('types','    let path = std::path::Path','emit(Some(&args[0]),None,args.get(2).map(String::as_str),32*check as u32)')
    grab('tests','    let src =','emit(Some(input),None,None,0)')
    grab('fmt','    let result =','emit(Some(input),None,None,64*canonical as u32+match mode {"--stdout"=>128,"--check"=>32,_=>0})')
    grab('lean','    let path =','emit(Some(&input),Some(&name),output.as_deref(),512*components as u32)')
    grab('check_cmd','    let report = if stdin_mode',r'''
        if stdin_mode && fix_mode {print!("C");return ExitCode::from(2)}
        let target=if stdin_mode {stdin_as.or(input).unwrap_or_else(||"app.contract".to_string())}
            else if let Some(t)=input {t} else {print!("U");return ExitCode::from(2)};
        emit(Some(&target),None,None,stdin_mode as u32+2*json_mode as u32+4*fix_mode as u32)''')
    (work/'dispatch.rs').write_text('\n'.join(code))
    rng=random.Random(4373)
    options=['--help','-h','--wrong','--name','--stdin','--stdin-as','--fix','--editor','-o','--check','--components','--canonical','--stdout','--uses','--filter','--verify','--json']
    cases=[[],['-h'],['--help'],['-h','foo'],[''],['--bad']]
    for name in names:
        for rest in [[],['app'],['-h'],['app','-o','output'],['--help','app'],['app','--name','--stdin'],['app','--stdin-as','other','--stdin'],['--stdin-as','file','query'],['--stdin','--fix'],['app','--stdout','--canonical'],['--name','--help','app'],['app','--filter','name'],['--verify','--json','app'],['-o','out','app'],['app','query'],['日'],['']]:
            cases.append([name]+rest)
        if name in ['build','preflight','migrate','verify','vocab','forma']:continue
        for opt in options:
            for rest in [[opt,'app'],['app',opt],[opt,opt,'app']]:
                cases.append([name]+rest)
        for i in range(50):
            cases.append([name]+rng.choices(options+['app','file','entry','日','','app'],k=rng.randrange(1,8)))
    (work/'dispatch.bin').write_bytes(b''.join(b''.join(v.encode()+b'\0' for v in case)+b'\n' for case in cases))

def generate(work):
    tests=[Path(__file__).with_name('dispatch.in').read_text()]
    counts={}
    for i,(args,reply) in enumerate(zip((work/'dispatch.bin').read_bytes().splitlines(),(work/'dispatch.expected').read_bytes().splitlines(),strict=True)):
        id_,kind,*vals=reply.split(b'\t')
        mode=[b'U',b'H',b'R',b'C'].index(kind)
        counts[mode]=counts.get(mode,0)+1
        flags,path,name,output=vals or [b'0',b'-',b'-',b'-']
        tests.append(f'pub fn test_cli_dispatch_{i}() -> bool:\n\treturn cli_command_compare(args: {literal(args)},id: {int(id_)},mode: {mode},rest: {args.find(bytes([0]))+1},flags: {int(flags)},input: {literal(path)},name: {literal(name)},output: {literal(output)})\n')
    (work/'dispatch_test.lsrk').write_text('\n'.join(tests))
    print(len(tests)-1,'dispatch vectors',counts)
