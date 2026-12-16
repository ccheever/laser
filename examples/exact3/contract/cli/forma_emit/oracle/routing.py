"""Perturb one actual generated binding per private-module test, in scratch only."""
import os,re,shutil,subprocess,shlex
from pathlib import Path
import stage

# A constant answer in an adapter would leave the corresponding assertion
# green when its binding is muted. Require one named failure per test.
tests = {
    'forma_gen': {
        'fe_gen_design': '''let path=PathBuf::from("a.forma");
        assert_eq!(gen_path(&Default::default(),Some(path.clone()),Path::new("."),Path::new("."),Path::new("app.contract")),Some(path));''',
        'fe_selected': '''
        let checked=exact_forma::check("forma t\\n\\ntheme\\n  example = #123456\\n",&contract_lower::forma_vocab()).unwrap();
        assert!(rust(&checked,"app.forma").contains("EXAMPLE"));''',
        'camel': 'assert_eq!(camel("hello-world"),"helloWorld");',
        'screaming': 'assert_eq!(screaming("helloWorld"),"HELLO_WORLD");',
    },
    'forma_import_css': {
        'fe_css_turn': (stage.root/'overlay_route.rs').read_text()+'''let token=Token{name:"ink".into(),value:"blue".into(),fixed:true,note:None};
        let diag=Refusal{line:Some(7),id:"broken".into(),message:"why".into(),shown:"diagnostic".into()};
        let mut refused=vec![];
        let mut header=css_header(&Default::default(),2,0);
        let req=crate::fe::call(ffi::cli_fe_css_turn,&header);
        assert_eq!(req,[b'I',11,34,1,1,0]);
        header[44..].copy_from_slice(&[req[1],req[2],req[3],req[0]]);
        let (retry,left,other)=next_css(header,7,&[token],&[diag],&mut refused);
        assert!(retry && left.is_empty() && other.is_empty());
        assert_eq!(refused[0].1,"`ink = blue`: [broken] why");''',
        'fe_cascade': '''let (items, errors)=read(":root{--a:red;--b:blue}html{--a:black}");
        assert!(errors.is_empty()); assert_eq!(items.len(),2); assert_eq!(items[0].value,"red");''',
        'fe_without': '''assert_eq!(without_block("abc","// forma:import x").unwrap().0,"abc");''',
        'fe_render_css': '''assert!(render("forma a\\n",None,"// forma:import x",&[]).0.contains("forma:end"));''',
    },
    'forma_import': {
        'fe_sources': '''let dir=crate::fe::fixture();
        std::fs::write(dir.join("a.json"),"a").unwrap();
        let items=read_source(&dir).unwrap();
        std::fs::remove_dir_all(dir).unwrap();
        assert_eq!(items,vec![("a.json".into(),"a".into())]);''',
        'fe_part': '''let root=crate::fe::fixture();
        let path=root.join("big");
        let text="x".repeat(crate::fe::PART-1)+"🍒"+&"é".repeat(crate::fe::PART);
        std::fs::write(&path,&text).unwrap();
        let value=read_source(&path);
        let expected=reference_source(&path);
        std::fs::remove_dir_all(root).unwrap();
        assert_eq!(value.unwrap(),expected.unwrap());''',
        'fe_order': '''let s="z".repeat(crate::fe::PART*2);
        let a=s.clone()+"z"; let b=s.clone()+"a";
        let fields=["z","1","a",&a,"a",&b,"a",&s,"q","2"];
        let mut expected=fields.chunks_exact(2).map(|p|(p[0].to_string(),p[1].to_string())).collect::<Vec<_>>();
        expected.sort();
        assert!(source_pairs(&fields,false)==expected);
        assert_eq!(source_pairs(&["",&a],true),vec![("source".to_owned(),a)]);
        assert_eq!(crate::fe::grow(1<<31),u32::MAX as usize);''',
        'fe_walk': (stage.root/'walk_route.rs').read_text(),
        'op_json': '''assert_eq!(op_json(&Op::RemoveToken{name:"ink".into()})["name"],"ink");''',
        'forma_marks_only': '''assert!(marks_only(&json!({"marks":[]})));''',
        'plan': '''assert!(plan(&json!({"kind":17}),None,&[]).is_err());''',
        'fe_prefix': '''let d=exact_forma::parse("forma t\\n").unwrap();
        assert!(matches!(import_with("unknown",&[],Some(&"x".repeat(129)),&d,"forma t\\n",&[],None), Some(Err(_))));''',
    },
    'forma_export': {
        'baselines': '''assert_eq!(baselines(Path::new("dir/app.forma")),Path::new("dir/.exact/forma-dtcg"));''',
        'fe_commit': '''let root=crate::fe::fixture();
        let text=export("forma t\\n\\ntheme\\n  ink = #112233\\n").unwrap();
        let kept=keep(&root.join("app.forma"),&text).unwrap();
        assert_eq!(std::fs::read_to_string(kept).unwrap(),text);
        std::fs::remove_dir_all(root).unwrap();''',
        'fe_prune': '''let all=(0..57).map(|i|{
            let ext=if i%7==0 {"JSON"} else {"json"};
            (PathBuf::from(format!("{i}.{ext}")),std::time::UNIX_EPOCH+std::time::Duration::from_secs(i%4))
        }).collect::<Vec<_>>();
        for pin in [None,Some("1.json"),Some("55.json"),Some("absent.json")] {
            let mut expected=all.iter().filter(|(p,_)|p.extension().unwrap()=="json").cloned().collect::<Vec<_>>();
            expected.sort_by(|(p,t),(q,u)|u.cmp(t).then(q.cmp(p)));
            if let Some(pin)=pin {expected.retain(|(p,_)|p!=Path::new(pin)); expected.drain(..15);}
            for size in [1,3,16,56,57] {assert_eq!(baseline_pages(all.clone(),pin,size),expected);}
        }''',
        'fe_evict': '''let root=crate::fe::fixture();
        for i in 0..18 {std::fs::write(root.join(format!("{i}.json")),"test").unwrap();}
        assert_eq!(baseline_files(&root,Some("0.json")).len(),2);
        std::fs::remove_dir_all(root).unwrap();''',
        'kept': '''let root=crate::fe::fixture();
        std::fs::write(root.join("test.json"),"test").unwrap();
        assert_eq!(kept_files(&root).len(),1);
        std::fs::remove_dir_all(root).unwrap();''',
    }
}

for module in tests:
    tests[module][module+'_run']='assert_eq!(run(&[]),std::process::ExitCode::from(2));'
for key in ['fe_charge','fe_limit','fe_retained']:
    tests['forma_export'][key]='''let root=crate::fe::fixture();
        let design=root.join("app.forma");
        let dir=baselines(&design);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("a.json"),"abc").unwrap();
        let values=kept(&design);
        std::fs::remove_dir_all(root).unwrap();
        assert_eq!(values, vec!["abc"]);'''

def check_result(report,log,cargo,code,mutant,wanted):
    # A failing run() assertion can flush its usage line before FAILED.
    out=log.read_text()
    pattern=r'^test (\S+::route_\S+) \.\.\. (?:usage: contract forma [^\n]*\n)?(ok|FAILED)$'
    outcomes=re.findall(pattern,out,re.M)
    matched={key for key,val in outcomes if val==('FAILED' if mutant else 'ok')}
    entry=dict(command=('FE_ROUTING_MUTANT=1 ' if mutant else '')+shlex.join(cargo),exit=code,matched=sorted(matched))
    report['rungs']['2'].append(entry)
    n=len(wanted)
    summary=f'{0 if mutant else n} passed; {n if mutant else 0} failed;'
    if len(outcomes)!=n or matched!=wanted or bool(code)!=mutant or summary not in out:
        print(out[-3500:])
        raise AssertionError((log,wanted-matched))
    print('adapter routing',len(matched),'mutant' if mutant else 'control',flush=True)

def route(report):
    uses=set()
    for name in [*tests,'fe']:
        uses.update(re.findall(r'ffi::cli_(\w+)',(stage.dest/(name+'.rs')).read_text()))
    covered={key for cases in tests.values() for key in cases}
    assert uses==covered, (uses-covered,covered-uses)
    folder=stage.tree/stage.cli/'fe_route'
    if folder.exists(): shutil.rmtree(folder)
    shutil.copytree(stage.dest,folder)
    with (folder.parent/'Cargo.toml').open('a') as f:
        f.write('\n[[test]]\nname="fe_route"\npath="fe_route/main.rs"\n')
    with (folder/'fe.rs').open('a') as f:
        f.write('''
pub fn fixture()->std::path::PathBuf{
    let path=std::env::temp_dir().join(format!("route-{}-{}",std::process::id(),std::thread::current().name().unwrap()));
    std::fs::create_dir_all(&path).unwrap();
    path
}
''')
    abi=folder/'emit.rs'
    text=abi.read_text()
    wanted=set()
    for module, cases in tests.items():
        with (folder/(module+'.rs')).open('a') as f:
            if module=='forma_import':
                stock=(stage.source/'forma_import.rs').read_text()
                read=stock[stock.index('fn read_source(path:'):stock.index('fn import_json')]
                f.write('\n'+read.replace('fn read_source','fn reference_source'))
            for key, body in cases.items():
                name='route_'+key
                wanted.add(module+'::'+name)
                f.write('\n#[test]\nfn '+name+'() {\n'+body+'\n}\n')
                start=text.index('pub fn cli_'+key+'(')
                at=text.index('{\n',start)+2
                answer={'forma_marks_only':'false','fe_charge':'-1'}.get(key,'1' if key.endswith('_run') else '0')
                text=text[:at]+'''    if std::env::var_os("FE_ROUTING_MUTANT").is_some() &&
        std::thread::current().name()==Some("'''+module+'::'+name+'''") {return Ok('''+answer+''');}
'''+text[at:]
    abi.write_text(text)
    cargo=['cargo','test','--offline','--locked','-p','contract','--test','fe_route','route_','--','--test-threads=1']
    for mutant in [False,True]:
        env=dict(os.environ)
        env.pop('FE_ROUTING_MUTANT',None)
        if mutant: env['FE_ROUTING_MUTANT']='1'
        proc=subprocess.run(cargo,cwd=stage.tree,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        log=stage.target.parent/('route-mutant.log' if mutant else 'route.log')
        log.write_text(proc.stdout)
        check_result(report,log,cargo,proc.returncode,mutant,wanted)
