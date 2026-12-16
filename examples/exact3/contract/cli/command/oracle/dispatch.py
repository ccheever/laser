import json,re
from group_runner import work,oracle,run,rustc,evidence,target,rust


def parser(src):
    main=(src/'main.rs').read_text()
    build=(src/'build.rs').read_text()
    names=['?']+re.findall(r'^        Some\("(\w+)"\) => ',main,re.M)
    assert len(names)==18
    # Stop at the first producer boundary in each original handler.
    source='const VERBS: &[&str]=&'+json.dumps(names)+';\n'
    source+='const PREFLIGHT_USAGE: &str="";\n'
    source+='macro_rules! println { ($($t:tt)*) => {} }\nmacro_rules! eprintln { ($($t:tt)*) => {} }\n'
    for name,marker in [('preflight','match contract::preflight'),('previews_cmd','let path = std::'),
                        ('why_cmd','let stdin_buf'),('gallery','let input = std::'),
                        ('symbols','let path = std::'),('sources','let graph = contract'),
                        ('types','let path = std::'),('tests','let src = match'),
                        ('fmt','let result = std::fs'),('lean','let path = std::'),
                        ('check_cmd','let report = if stdin_mode')]:
        text=build if name=='preflight' else main
        at=text.index('fn '+name+'(')
        code=text[at:text.index(marker,at)]
        code=code.replace('return fix_uses(input)','return observed(Some(input),None,8,None,None)')
        if name=='types':
            code=code[:code.index('    generate:')]+code[code.index(') -> ExitCode {'):]
        if name=='check_cmd':
            # Map the two early exits to separate actions.
            code+='if stdin_mode && fix_mode {return ExitCode::from(4);}\n'
            code+='if !stdin_mode && input.is_none() {return ExitCode::from(2);}\n'
        values={
            'preflight':'Some(app),None,json as u32,None,target',
            'previews_cmd':'Some(path_str),None,verify as u32*2+json_flag as u32+stdin as u32*8,filter.as_deref(),None',
            'why_cmd':'Some(path_str),None,stdin as u32*8,Some(query),None',
            'gallery':'Some(input),Some(out),0,None,None',
            'symbols':'Some(input),None,stdin*8+editor*2,name,None',
            'sources':'Some(input),None,0,None,None',
            'types':'Some(&args[0]),args.get(2).map(String::as_str),check as u32,None,None',
            'tests':'Some(input),None,0,None,None',
            'fmt':'Some(input),None,canonical as u32+match mode {"--check"=>2,"--stdout"=>4,_=>0},None,None',
            'lean':'Some(input.as_str()),output.as_deref(),components as u32,Some(&name),None',
            'check_cmd':'if stdin_mode {stdin_as.as_deref().or(input.as_deref())} else {input.as_deref()},None,json_mode as u32+fix_mode as u32*2+stdin_mode as u32*8,None,None'}[name]
        source+=code+'observed('+values+')\n}\n'
    source+=(oracle/'dispatch/cases.rs').read_text()
    source+=main[main.index('fn surface_warnings('):main.rindex('}',0,main.index('fn tests('))+1]
    return names,source


def dispatch(build,replay,vectors,literal,packed,src,deps,limit=1000000):
    build('dispatch')
    if limit==1000000: build('usage')
    verbs,source=parser(src)
    (work/'dispatch.rs').write_text(source)
    (work/'build.rs').write_text((src/'build.rs').read_text()+'\n'+(oracle/'observe.rs').read_text())
    cases=[[],['--help'],['-h'],['-h','x'],['unknown'],['']]
    for verb in verbs[1:]:
        for tail in [[],['--help'],['-h'],['a'],['a','b'],['--bad'],['']]:
            cases.append([verb,*tail])
    for line in '''build --json
build a --json
check --stdin
check --fix --stdin
check --stdin-as
check --stdin-as other --stdin a --fix
check --stdin-as other --stdin --json
check --stdin-as other
check a --fix --json
check --bad -h
check --stdin-as --help
preflight a --target
preflight a --target web --json
preflight a --target web --target web
preflight a --json --json
preflight a --target other
preflight --help --json
symbols --editor --stdin a --name --stdin
symbols --editor --editor a
symbols --stdin --stdin a
symbols --editor --editor --help
symbols a --name --editor
symbols a --name
symbols a b c
symbols a b c d
symbols a --stdin --name x --editor
fmt --uses a
fmt a --uses
fmt a --stdout --check
fmt --check a --canonical
fmt --canonical --canonical a
fmt --stdout a
fmt --canonical --help
fmt --uses --check
fmt -x b
fmt b -x
lean --name --help a
lean --components a -o file
lean --components -h
lean a --name
lean a -o
lean --name x --name y a -o q -o r
previews --verify --json a --filter p
previews --filter
previews --filter -h
previews --stdin-as a
previews --stdin-as
previews --stdin --filter a b
why x --stdin-as a
why --json a b --stdin
why --stdin-as
why a b c
gallery -o x y
gallery x -o y
gallery x y z
types a --check -o b
types a -o --bad
types --check --help
types --check --check a
types a -o b
rust --check a
rust a -o b
check a --editor'''.splitlines():
        cases.append(line.split())
    (work/'dispatch.json').write_text(json.dumps(cases))
    rustc('dispatch','dispatch','-L','native=.','-l','static=dispatch',deps=deps)
    text=run(2,'dispatch_generated',['./dispatch',str(limit)])
    total,counts=text.split(' ',1)
    assert int(total)==limit and sum(json.loads(counts))==int(total)
    evidence['rungs']['2'][-1].update(cases=int(total),actions=json.loads(counts))
    rows=run(2,'dispatch_rows',['./dispatch',target/'release/contract'],EXACT_ROOT=rust)
    vectors('dispatch',rows)
    scan='from "dispatch.lsrk" import cli_main, cli_build_run, cli_build_preflight\n'
    usage='from "usage.lsrk" import cli_command_usage, cli_command_stdout\n'
    for i,line in enumerate(rows.splitlines()):
        args,verb,action,message,operands=json.loads(line)
        scan+=f'''pub fn test_cli_dispatch_{i}() -> bool:
	var job: FixedArray[u32,10]=fixed_new()
	let action=cli_main(argv: {packed(args)}, edit job: job.as_mut_slice())
	return job[8]=={verb} and action=={action}'''
        if verb: scan+=f' and job[9]=={len(args[0])+1}'
        if action:
            scan+=f' and job[0]=={1 if action in (1,3) else 2} and job[1]=={0 if action==1 else 2}'
        if operands:
            tail=packed(args[1:])
            scan+=f' and job[2]=={operands[2]}'
            for slot,word in zip([0,1,4,7],[operands[0],operands[1],operands[3],operands[4]]):
                if slot==7 and verb!=3: continue
                if slot in (1,4) and verb==3: continue
                if word is None:
                    scan+=f' and job[{slot}]==4294967295'
                else:
                    offsets=[]
                    off=0
                    for arg in args[1:]:
                        if arg==word: offsets.append(off)
                        off+=1+len(arg.encode())
                    if verb==9 and slot==4 and word=='program': offsets.append(4294967295)
                    assert offsets, (args,word)
                    scan+=' and ('+' or '.join(f'job[{slot}]=={n}' for n in offsets)+')'
        scan+='\n'
        if message:
            n=len(message.encode())
            usage+=f'''pub fn test_cli_usage_{i}() -> bool:
	var dst: FixedArray[u8,{n}]=fixed_new()
	let n=cli_command_usage(id: {verb}, action: {action}, edit dst: dst.as_mut_slice())
	return n=={n} and dst.as_slice().eq_at(0,{literal(message.encode())})
'''
    replay('dispatch',scan+(oracle/'dispatch/tests.in').read_text())
    if limit==1000000: replay('usage',usage+(oracle/'usage/tests.in').read_text())
