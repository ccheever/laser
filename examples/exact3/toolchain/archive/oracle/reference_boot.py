"""Keep the actual Rust selectors and stop at each operation boundary."""
def selector(main):
    s=main[main.index('    let args:'):main.index('    let f = Fetch {')]
    def cut(start,end,body):
        nonlocal s
        a=s.index(start)
        b=s.index(end,a)
        s=s[:a]+body+s[b:]
    cut('std::env::args_os()', '.map(|s| s.into_string())','raw.into_iter()')
    s=s.replace('TARGET.is_empty()', 'target.is_empty()').replace('std::env::consts::OS','os').replace('std::env::consts::ARCH','arch')
    cut('        println!("{TARGET}");', '    if args.first()', '        return Ok((1,0,0,0));\n    }\n')
    cut('        let component:', '    if args.first()', '        return Ok((2,0,0,0));\n    }\n')
    cut('        let component:', '    if args.first()', '        return Ok((3,u32::from(verified)*2,base,0));\n    }\n')
    cut('        let verified =\n            catalog::','    #[cfg(windows)]','''
        let slots: Vec<_>=args.iter().enumerate().skip(1).filter(|(_,v)|!v.starts_with('-')).map(|(i,_)|i).collect();
        assert_eq!((origin,anchor),(&args[slots[0]].as_str(),&args[slots[1]].as_str()));
        return Ok((4,u32::from(airgapped)+4*u32::from(as_json)+8*u32::from(all_pages),slots[0],slots[1]));
    }
''')
    s=s.replace('    #[cfg(windows)]\n    if matches!', '    if windows && matches!').replace('    #[cfg(unix)]\n','')
    cut('            let app = Path::new(app);','    let usage =','''            return Ok((5,0,0,0));
        }
    }
''')
    cut('    let location =', '    if args[split + 1]', '''    let flags=u32::from(airgapped)+2*u32::from(verify_requested);
    *launch=Some((flags,split));
''')
    cut('        let cache =', 'match &args[split + 2..]', '        return ')
    for pattern,next_pattern,tag in [('[] => (','[flag] if flag == "--check"',7),('[flag] if flag == "--check" => (','[flag] if flag == "--core-only"',8),('[flag] if flag == "--core-only" => (','_ => {',9)]:
        cut(pattern,next_pattern,pattern[:-1]+f'Ok(({tag},flags,split,0)),\n            ')
    s=s[:s.index('        println!("{}", update.text());')]
    return '''fn reference(raw:Vec<OsString>,target:&str,windows:bool,os:&str,arch:&str,launch:&mut Option<(u32,usize)>)->Result<(u32,u32,usize,usize)>{
'''+s+'    }\n    Ok((6,flags,split,0))\n}\n'
