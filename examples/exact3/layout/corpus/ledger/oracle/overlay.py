from pathlib import Path
import runpy

def replace(s,name,body):
    i=s.index('{',s.index('fn '+name+'('))
    return s[:i+1]+'\n    '+body+s[s.index('\n}',i):]

def install(src,original):
    bridge=runpy.run_path('ledger/oracle/score_source.py')
    read=runpy.run_path('ledger/oracle/source.py')['read']
    main=src/'main.rs'
    s=main.read_text()
    main.write_text(s[:s.index('fn run(')]+read('dispatch')+s[s.index('fn main('):]+'\nmod lc_ledger;\n')
    (src/'lc_ledger.rs').write_text(read('adapter')+bridge['bridge']()+Path('styles/oracle/pack.rs').read_text())
    s=(original/'ledger.rs').read_text()
    for name,call in {
        'recoverable':'crate::lc_ledger::recoverable(corpus,stored)',
        'scored':'crate::lc_ledger::score(corpus,document,expected,reading,true,None)',
        'scored_by':'crate::lc_ledger::score(corpus,document,expected,reading,true,Some(digest))',
        'matched_seeds':'crate::lc_ledger::matched(corpus,set,ledger)',
        'ledger_difference':'crate::lc_ledger::difference(before,after)',
        'write_seed_runs':'output.push_str(&crate::lc_ledger::runs(seeds));',
        'check_floor':'crate::lc_ledger::check_floor(set,&recorded.iter().copied().collect::<Vec<_>>(),&current.iter().copied().collect::<Vec<_>>(),refresh)',
        'strata':'crate::lc_ledger::strata(document)',
        'shape':'crate::lc_ledger::shape(node,kinds as u32,None)',
    }.items(): s=replace(s,name,call)
    s=s[:s.index('#[derive(Default)]\nstruct Summary')]+read('summary')+'\n'+s[s.index("/// A document's layout shape"):]
    s=s[:s.index('fn distinct(')]+s[s.index('fn path('):]
    # The original private check_floor still accepts the sets constructed
    # by its Rust test. Live comparisons borrow the two K-produced slices.
    s=s.replace('matched: BTreeSet<u64>,','matched: Vec<u64>,')
    s=s.replace('-> Result<BTreeSet<u64>, String> {','-> Result<Vec<u64>, String> {')
    i=s.index("fn run(corpus:")
    s=s[:i]+read('replay_set')+s[s.index('fn ledger_difference(',i):]
    s=s[:s.index('pub fn verify()')]+read('publication')+'\n'+s[s.index('#[cfg(test)]\nmod tests'):]
    (src/'ledger.rs').write_text(bridge['replace_methods'](s))
    s=(original/'shape.rs').read_text()
    (src/'shape.rs').write_text(replace(s,'key','crate::lc_ledger::shape(document,2,Some(d))'))
    # Keep the reducer provenance check tied to exactly the pinned sources.
    s=(original/'reduce.rs').read_text()
    for name in ['reduce','shape']:
        (src/(name+'.reference')).write_bytes((original/(name+'.rs')).read_bytes())
        s=s.replace('include_str!("'+name+'.rs")','include_str!("'+name+'.reference")')
    s=replace(s,'score','let [a,b,c,d]=crate::lc_ledger::score_tree(document); (a as usize,b as usize,c as usize,d as usize)')
    s=replace(s,'change','''let delta=crate::lc::lc_reduce_change(d.edge.as_bytes(),d.expected.is_some()&&d.actual.is_some(),d.expected.unwrap_or_default(),d.actual.unwrap_or_default()).unwrap();
    if delta==0x100000000 {Change::Presence(d.expected,d.actual)} else {Change::Delta(delta)}''')
    s=replace(s,'alignment_in_scope','''let props:Vec<_>=node.properties.iter().map(|p|p.kind() as i32).collect();
    crate::lc::lc_reduce_alignment_in_scope(node.display() as i32,parent as i32,&props).unwrap()''')
    (src/'reduce.rs').write_text(runpy.run_path('ledger/oracle/source.py')['candidates'](s))
    s=(original/'representatives.rs').read_text()
    s=replace(s,'parse','crate::lc_ledger::parse(html,rows)')
    i=s.index('    for line in clusters.lines()')
    s=s[:i]+"""    let mut offset=0;
    while let Some([at,end,next])=crate::lc_ledger::line(clusters,offset) {
        let line=&clusters[at..end];
        offset=next;
"""+s[s.index('        let fields:',i):]
    s=s.replace('seed.parse().map_err(|_| "bad seed")?', 'crate::lc_ledger::seed_number(seed)?')
    i=s.index('        let fields: Vec<_> = line.split')
    s=s[:i]+'''        let [_, key, seed, difference, _, html, chrome, engine]=crate::lc_ledger::fields(line)?;
'''+s[s.index('        let result = (||',i):]
    i=s.index('            let (frames, first) = match read_for')
    s=s[:i]+'''            let reading=read_for(corpus, &document)?;
            let (code,first)=crate::lc_ledger::compare_reading(&chrome,&reading);
            if code>=3 {
                let reason=match &reading {
                    Reading::Refused(s) | Reading::Trapped(s)=>s,
                    _=>unreachable!(),
                };
                return Err(crate::lc_ledger::rejected(code, reason));
            }
            let frames=match &reading {
                Reading::Frames(actual)=>crate::lc_ledger::frame_text(actual),
                _=>String::new(),
            };
'''+s[s.index('            let text = first.map',i):]
    i=s.index('            if frames != engine')
    (src/'representatives.rs').write_text(s[:i]+'''            let recomputed=first.map(|d|crate::shape::key(&document,d)).unwrap_or_default();
            crate::lc_ledger::verdict(engine,&frames,difference,text.as_deref(),key,&recomputed)
'''+s[s.index('        })();',i):])
    with (src/'lc_ledger.rs').open('a') as f: f.write('\n'+read('binding')+read('recovery'))
    p=src/'reduce.rs'
    s=replace(p.read_text(),'binding','''let captures=read_data(&corpus.file("development.frames"))?;
    crate::lc_ledger::binding(ledger,&REDUCER.concat(),&read_data(RULES)?,&captures)''')
    s=replace(s,'verify_clusters','''let key=if file.contains('\\n'){binding(corpus,ledger)?}else{String::new()};
    crate::lc_ledger::verify_clusters(file,ledger,&key)''')
    p.write_text(s)
    s=s[:s.index('fn minimize(')]+read('selection')+'\n'+s[s.index('fn cluster('):]
    i=s.index('fn dev_case(',s.index('fn compact_frames('))
    s=s[:i]+s[s.index('pub fn inspect(',i):]
    i=s.index('    let mut clusters: BTreeMap')
    s=s[:i]+'''    let mut reductions=Vec::new();
'''+s[s.index('    let mut candidates = 0;',i):]
    i=s.index('            cases += 1;')
    s=s[:i]+'''            reductions.push((cluster(&reduced),seed,reduced));
        }
    }
    let cases=reductions.len();
    let clusters=groups(&reductions);
'''+s[s.index('    let mut body = String::from(COLUMNS);',i):]
    i=s.index('    for (shape, (count, seed, smallest))')
    s=s[:i]+'''    for (count,index) in clusters {
        let (shape,seed,smallest)=&reductions[index];
        let rule=rules.get(shape).map_or("unattributed", String::as_str);
'''+s[s.index('        writeln!(body,',i):]
    p.write_text(s)
    p=src/'representatives.rs'
    s=p.read_text()
    i=s.index('fn declarations(')
    s=s[:i]+s[s.index('fn parse(',i):]
    s=s.replace('let rows = declarations(corpus);','let rows = crate::lc_ledger::declarations(corpus);')
    s=s.replace('let document = parse(html, &rows)?;', 'let document = crate::lc_ledger::parse_table(html, &rows)?;')
    p.write_text(s)
    s=s.replace('let mut checked = 0;', 'let mut state = [0;2];').replace('let mut failures = Vec::new();','let mut failures = String::new();')
    i=s.index('        match result {')
    p.write_text(s[:i]+'''        let reply = crate::lc_ledger::text(128, |dst| {
            crate::lc::lc_representatives_reply(seed.as_bytes(), result.as_ref().err().map_or("",String::as_str).as_bytes(),result.is_err(),&mut state,dst).unwrap()
        });
        failures.push_str(&reply);
    }
    if state[1]==0 { Ok(state[0] as usize) } else { Err(failures) }
'''+s[s.index('\n}',i):])
    s=main.read_text()
    i=s.index('fn main()')
    main.write_text(s[:i]+'''fn main() {
    let result=run(&std::env::args().skip(1).collect::<Vec<_>>());
    let code=lc::lc_main_status(if result.is_ok() {10} else {11}).unwrap();
    if let Err(error)=result { eprintln!("{error}"); }
    if code!=0 { std::process::exit(code); }
'''+s[s.index('\n}',i):])
    with (src/'lc_ledger.rs').open('a') as f: f.write('\n'+read('report'))
    p=src/'reduce.rs'
    s=p.read_text()
    i=s.index('        let (actual, difference) = match')
    s=s[:i]+'''        let Some((actual,difference))=crate::lc_ledger::measure(&expected,read(&document)?) else {return Ok(None)};
'''+s[s.index('        Ok(Some(Self {',i):]
    i=s.index('    fn witness(')
    s=s[:i]+'''    fn witness(&self) -> Witness {
        let d=self.difference;
        let [id, display, parent, _, delta]=crate::lc_ledger::target(&self.document,d);
        Witness { id:id.try_into().unwrap(), display:crate::lc_ledger::display(display),
            parent:crate::lc_ledger::display(parent), edge:d.edge,
            change:if delta==0x100000000 {Change::Presence(d.expected,d.actual)} else {Change::Delta(delta)} }
    }
'''+s[s.index('    fn output(',i):]
    s=s[:s.index('fn visit_with_parent')]+s[s.index('fn alignment_in_scope'):]
    i=s.index('    fn output(')
    s=s[:i]+'''    fn output(&self,count:usize,seed:u64,shape:&str,rules:&str)->String{
        crate::lc_ledger::reduction(count,seed,shape,&self.difference.to_string(),rules,&self.document.html(),&render_frames(&self.expected),&render_frames(&self.actual))
    }'''+s[s.index('\n}',i):]
    i=s.index('        reduced.output("")')
    s=s[:i]+'''        reduced.output(0,seed,"",""),
'''+s[s.index('        captures',i):]
    s=s.replace('let rules = rules()?;', 'let rules = read_data(RULES)?;').replace('String::from(COLUMNS)','String::new()')
    i=s.index('        let rule=rules.get(shape)')
    s=s[:i]+'''        body.push_str(&smallest.output(count,*seed,shape,&rules));
    }
    let ledger=read_data(&corpus.file("development.tsv"))?;
    let file=crate::lc_ledger::publish(&binding(corpus,&ledger)?,&body);
    atomic_write(&data_path(&corpus.file(CLUSTERS)),&file)
'''+s[s.index('\n}',i):]
    s=s[:s.index('const COLUMNS:')]+s[s.index('pub fn all('):]
    p.write_text(s)
    s=s.replace('Browser::start_for(', 'Session::start_for(').replace('browser: &mut Browser,','browser: &mut Session,')
    p.write_text(s+'\n'+read('session'))
