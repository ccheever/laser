"""Remove handler parsers in the scratch CLI. The producer bodies are unchanged."""
def install(src, jobs):
    path=src/'main.rs'
    main=path.read_text()
    handlers=[
        ('previews_cmd','let path = std::', 'path_str: &str, verify: bool, json_flag: bool, stdin: bool, filter: Option<&str>',
          'get(0).unwrap(), flags&2!=0, flags&1!=0, flags&8!=0, get(4)'),
        ('why_cmd','let stdin_buf','path_str: &str, query: &str, stdin: bool',
          'get(0).unwrap(), get(4).unwrap(), flags&8!=0'),
        ('gallery','let input = std::','input: &str, out: &str','get(0).unwrap(), get(1).unwrap()'),
        ('symbols','let path = std::','input: &str, name: Option<&str>, stdin: u32, editor: u32',
          'get(0).unwrap(), get(4), (flags>>3)&1, (flags>>1)&1'),
        ('sources','let graph = contract','input: &str','get(0).unwrap()'),
        ('tests','let src = match','input: &str','get(0).unwrap()'),
        ('fmt','let result = std::fs','input: &str, canonical: bool, mode: u32','get(0).unwrap(), flags&1!=0, flags&6'),
        ('lean','let path = std::','input: &str, components: bool, name: &str, output: Option<&str>',
          'get(0).unwrap(), flags&1!=0, get(4).unwrap_or("program"), get(1)'),
        ('check_cmd','let report = if stdin_mode','target: &str, json_mode: bool, fix_mode: bool, stdin_mode: bool',
          'get(0).unwrap_or("app.contract"), flags&1!=0, flags&2!=0, flags&8!=0')]
    for name,marker,formals,actual in handlers:
        start=main.index('fn '+name+'(args:')
        end=main.index(marker,start)
        main=main[:start]+'fn '+name+'('+formals+') -> ExitCode {\n    '+main[end:]
        old=name+'(&args[1..])'
        assert jobs.count(old)==1
        jobs=jobs.replace(old,name+'('+actual+')')
    jobs=jobs.replace('7 => fmt(', '7 if flags==8 => fix_uses(get(0).unwrap()),\n        7 => fmt(')
    main=main.replace('"--stdout" => {','4 => {').replace('"--check" if before','2 if before').replace('"--check" => ExitCode::SUCCESS','2 => ExitCode::SUCCESS')
    a=main.index('fn types(')
    b=main.index('    generate:',a)
    c=main.index('    let usage = format!',b)
    d=main.index('    if let Ok(surfaces)',c)
    e=main.index('fn surface_warnings',d)
    body=main[d:e].replace('args[0]','input').replace('args.get(2)','output')
    main=main[:a]+'''fn types(input: &str, output: Option<&str>, check: bool, command: &str,
'''+main[b:c]+'''    let path = std::path::Path::new(input);
'''+body+main[e:]
    for verb,file in [('types','app.d.ts'),('rust','shapes.rs')]:
        old='types(&args[1..], "'+verb+'", "'+file+'",'
        assert old in jobs
        jobs=jobs.replace(old,'types(get(0).unwrap(), get(1), flags&1!=0, "'+verb+'",')
    a=main.index('    let report = if stdin_mode')
    b=main.index('        use std::io::Read',a)
    c=main.index('        let target = stdin_as',b)
    d=main.index('        let path = std::path::Path::new(&target);',c)
    main=main[:a]+'''    let report = if stdin_mode {
'''+main[b:c]+'''        contract::check_path_source(std::path::Path::new(target), &buf)
    } else {
'''+main[d:]
    path.write_text(main)
    return jobs
