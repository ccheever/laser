from pathlib import Path
from verify_vectors import literal

def prepare(rust,work):
    src=(rust/'contract/cli/src/build.rs').read_text()
    original=src[src.index("pub(crate) fn preflight"):src.index("    match contract::preflight(")]
    targets=next(l for l in (rust/'contract/cli/src/module_targets.rs').read_text().splitlines() if l.startswith('pub const MODULE_TARGETS:'))
    header='''use std::process::ExitCode;
use std::io::BufRead;
macro_rules! eprintln {($($x:tt)*)=>{std::println!("2")}}
macro_rules! println {($($x:tt)*)=>{std::println!("1")}}
mod contract {'''+targets+'}\n'
    end=r'''
    std::println!("0 {} {}",json,target.unwrap_or("-"));
    ExitCode::SUCCESS
}
fn main(){
    for line in std::io::stdin().lock().lines(){
        let args:Vec<String>=line.unwrap().split_terminator('\0').map(str::to_owned).collect();
        let _=preflight(&args);
    }
}
'''
    (work/'preflight.rs').write_text(header+original+end)
    items=[[],['--help'],['-h'],['-h','--json'],['app'],['app','--target'],['app','--json','--json'],['app','-bad']]
    for t in ['ios','macos','tvos','android','web','linux','windows','unknown','','--json']:
        for args in [[],['--json'],['--target',t],['invalid']]:
            items.append(['app','--target',t]+args)
            items.append(['app']+args+['--target',t])
    data=[b''.join(s.encode()+b'\0' for s in case) for case in items]
    (work/'preflight.bin').write_bytes(b'\n'.join(data)+b'\n')
    return data

def generate(work,data,output):
    p=work/'options_test.lsrk'
    tests=[p.read_text().replace('import CliBuildArgs, cli_build_options','import CliBuildArgs, cli_build_options, CliPreflightArgs, cli_preflight_options')]
    for i,(args,result) in enumerate(zip(data,output.splitlines(),strict=True)):
        op,*fields=result.split()
        expr=f'r.op=={op}'
        if fields:
            flag,target=fields
            expr+=f' and r.json=={flag}'
            if target=='-':expr+=' and r.target==4294967295'
            else:expr+=f' and cli_equal_arg(data:,at: r.target,value: {literal(target.encode())})'
        tests.append(f'pub fn test_cli_preflight_{i}() -> bool:\n\tlet data={literal(args)}\n\tlet r=cli_preflight_options(args: data)\n\treturn {expr}\n')
    p.write_text('\n'.join(tests))
