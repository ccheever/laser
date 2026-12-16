import json, re, shutil
from group_runner import oracle, rustc, run, work, target, evidence, rust


def verify(build,replay,vectors,literal,packed):
    build('verify')
    source=(rust/'contract/cli/src/verify.rs').read_text()
    cases=[([],0),(['a'],0),(['a'],1),(['a'],255),(['a'],42),(['a'],-1),
           (['a'],-2),(['missing'],0),(['a','a'],0),(['--bad'],0),
           (['--help'],0),(['a','-h'],0),(['--runner-only','--types','a'],0),
           (['--types','--types','a','--runner-only'],0)]
    for flag in ['--prove','--walks','--steps','--walk-seed','--confirm']:
        cases += [([flag],0),(['a',flag,'-h'],0),([flag,'a','a',flag,''],0)]
    (work/'verify.json').write_text(json.dumps(cases))
    shutil.copy(oracle/'verify.rs',work)
    rustc('verify','capture_verify',deps=('serde_json',))
    rows=run(2,'verify_rows',['./capture_verify',target/'release/contract'])
    vectors('verify',rows)
    code='from "verify.lsrk" import cli_verify_run, cli_command_length\n'
    count=0
    def case(argv,history,op,stream,exitcode,output,reason='',root='/sdk',canonical='/sdk/a',program='mycargo',size=1024,status=None):
        nonlocal code,count
        data=output.encode()
        if status is None: status=len(data)
        loglen=len(history)*5
        code+=f'''pub fn test_cli_verify_{count}() -> bool:
	var dst: FixedArray[u8,1024]=fixed_new()
	var meta: FixedArray[u32,10]=fixed_new()
	var log: FixedArray[i64,15]=fixed_new()
'''
        count+=1
        for n,value in enumerate(history):
            code+=f'\tlog[{5*n}]=11\n\tlog[{5*n+1}]=12\n\tlog[{5*n+2}]={n}\n\tlog[{5*n+3}]={value}\n'
        code+=f'''	let n=cli_verify_run(args: {packed(argv)}, root: {literal(root.encode())}, cargo: {literal((program or "").encode())}, canonical: {literal(canonical.encode())}, reason: {literal(reason.encode())}, supplied: {str(program is not None).lower()}, session: 11, generation: 12, log: log.as_slice().take({loglen}), edit meta: meta.as_mut_slice(), edit dst: dst.as_mut_slice().take_mut({size}))
	if n!={status}: return false
'''
        if status<0:
            code+='\treturn meta[0]==0\n'
            return
        code+='\treturn '+' and '.join(f'meta[{i}]=={v}' for i,v in enumerate(
            [11,12,len(history),op,stream,0,0,len(data),0,exitcode]))
        if data: code+=f' and dst.as_slice().eq_at(0,{literal(data)})'
        code+='\n'
    for row in rows.splitlines():
        args,child,result,out,err=json.loads(row)
        if child==-2:
            case(args,[0,-1],0,2,result,err)
        elif child==-1:
            case(args,[0,0,-1],0,2,result,err,err.split(': ',2)[2].rstrip('\n'))
        elif args==['missing']:
            case(args,[-1],0,2,result,err,err.split(': ',1)[1].rstrip('\n'))
        elif out.startswith('/sdk\0'):
            case(args,[],21,0,0,'a',size=1)
            case(args,[0],22,0,0,'/sdk/semantics/lakefile.toml')
            case(args,[0,0],23,0,0,out,size=len(out.encode()))
            case(args,[0,0,child],0,0,result,'')
        else:
            case(args,[],0,1 if out else 2,result,out or err)
    # The crate unit test inspects cwd and all words, including the fallback tool.
    unit=source.split('fn runs_cargo_from_the_sdk_root')[1]
    root,file=re.findall(r'Path::new\("([^"]+)"\)',unit)
    words=re.findall(r'"([^"]+)"',unit.split('args,\n')[-1])
    assert words[-2]==file
    case(['a',words[-1]],[0,0],23,0,0,'\0'.join([root,'cargo',*words,'']),root=root,canonical=file,program=None)
    case(['a'],[0],22,0,0,'/semantics/lakefile.toml',root='/')
    case(['a'],[0],22,0,0,'semantics/lakefile.toml',root='')
    for history,expected in [([0,0,-2],1),([0,0,256],255),([0,0,254],254)]:
        case(['a'],history,0,0,expected,'')
    for hist in [[],[0],[0,0]]:
        case(['a'],hist,0,0,0,'',size=0,status=-1)
    case(['a'],[0,-1],0,2,2,'contract verify: the semantics are not at /semantics\n',root='/')
    case(['a'],[0,-1],0,2,2,'contract verify: the semantics are not at semantics\n',root='')
    case(['-h'],[0],0,0,0,'',status=-2)
    replay('verify',code+(oracle/'verify/tests.in').read_text())
    generated(source)


def generated(source):
    # Keep every statement of Rust's parsing prefix. Capture writes and
    # stop at the first filesystem call to compare the chosen path and rest.
    usage=source.split('USAGE: &str = "')[1].split('";')[0]
    (work/'verify_usage.txt').write_text(usage)
    body=source.split('pub fn run(args: &[String]) -> ExitCode {')[1].split('    let file = match Path::')[0]
    capture='''fn parse(args: &[String],output: &mut String,path: &mut Option<String>,pass: &mut Vec<String>) -> ExitCode {
    use std::fmt::Write;
    macro_rules! println { ($($t:tt)*) => {writeln!(output,$($t)*).unwrap()} }
    macro_rules! eprintln { ($($t:tt)*) => {writeln!(output,$($t)*).unwrap()} }
'''
    body+='    *path = Some(file);\n    *pass = rest;\n    ExitCode::SUCCESS\n}\n'
    (work/'verify_gen.rs').write_text((oracle/'verify/generate.rs').read_text()+capture+body)
    rustc('verify_gen','verify_gen','-L','native=.','-l','static=verify')
    text=run(2,'verify_generated',['./verify_gen'])
    count,_,ok,_=text.split()
    assert int(count)>=1000000 and 0<int(ok)<int(count)
    evidence['rungs']['2'][-1].update(cases=int(count),paths=int(ok))
