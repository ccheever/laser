from overlay import sub

def observe_windows(text):
    # Observe the selected match arm. Never substitute the computed reply.
    text=sub(text,'} => candidates\n                .get(path)\n                .cloned()\n                .or_else(|| windows.row_panel_facts(path)),','''} => {
                let keys=bridge::paths(candidates,path);
                let mut input=vec![0,0,1];
                input.extend(keys);
                candidates.get(path).cloned().map(|r| {
                    let i=candidates.keys().position(|k|*k==path).unwrap();
                    trace::record("windows",&input,&[i as u32+2]);
                    r
                }).or_else(|| {
                    trace::record("windows",&input,&[1]);
                    windows.row_panel_facts(path)
                })
            },''')
    text=sub(text,'Self::Hook(hook) => Some(','''Self::Hook(hook) => {
                trace::record("windows",&[0,1,1],&[0]);
                Some(''')
    text=sub(text,'            ),\n        }','            )},\n        }')
    text=sub(text,'    let waiting: Vec<String>', '''    let mut input=vec![2,1,collecting_rows(program) as u32];
    input.extend(rows.iter().map(|r|r.waiting.len() as u32));
    let refs:Vec<_>=rows.iter().enumerate().flat_map(|(i,r)| r.waiting.iter().enumerate()
        .map(move |(j,s)|(s.clone(),i as u32,j as u32))).collect();
    let waiting: Vec<String>''')
    text=sub(text,'        let facts = Facts {','''        let mut pool=refs;
        let mut answer=Vec::new();
        for s in &waiting {
            let index=pool.iter().position(|(t,_,_)|t==s).unwrap();
            let (_,i,j)=pool.remove(index);
            answer.extend([i,j]);
        }
        trace::record("windows",&input,&answer);
        let facts = Facts {''')
    text=sub(text,'String::new(), facts));\n    }','String::new(), facts));\n    } else { trace::record("windows",&input,&[]); }')
    text=sub(text,'    let fresh = BTreeMap::new();','''    let loan=at.patch.and_then(|p|p.downcast_ref::<TabPatch>());
    let observe=|id:u32|trace::record("windows",&[1,1,candidates.contains_key("") as u32,
        at.kept.is_some_and(|r|r.is::<TabRows>()) as u32,loan.is_some() as u32,
        loan.is_some_and(|p|p.replacement_facts.is_some()) as u32,
        at.outer.is_some() as u32,at.windows.panels.is_some() as u32],&[id]);
    let fresh = BTreeMap::new();''')
    text=sub(text,'        Blocks {\n            top: rows.clone(),','        observe(7);\n        Blocks {\n            top: rows.clone(),')
    text=sub(text,'        match patch {','''        observe(match patch { None=>4,Some(p) if p.replacement_facts.is_some()=>6,_=>5 });
        match patch {''')
    text=sub(text,'        Blocks {\n            top: at','''        observe(if at.outer.is_some() {3} else if at.windows.panels.is_some() {2} else {1});
        Blocks {
            top: at''')
    return text

def observe_facts(code):
    code=sub(code,'    let mut out = Vec::new();','''    let mut out = Vec::new();
    let projection=projection::input(nodes,holes);
    let mut serial=vec![projection.nodes.len() as u32,tabbed.panels.len() as u32,
        tabbed.windows.len() as u32,projection.spans.len() as u32];
    serial.extend(projection.nodes);
    serial.extend(&tabbed.panels);
    serial.extend(&tabbed.windows);
    serial.extend(projection.spans);
    serial.extend(projection.text.into_iter().map(u32::from));
    let mut answer=vec![0,nodes.len() as u32];
    answer.extend(nodes.iter().map(|n|n.declaration));''')
    code=sub(code,'                out.push(Fact {','''                let source=projection.keys.iter().position(|s| core::ptr::eq(*s,n.row.key.as_str())).unwrap();
                let number=hole.as_ref().map_or(0,|h|1+holes.iter().position(|s|s==h).unwrap() as u32);
                answer.extend([source as u32,up.map_or(0,|u|u+1),direct as u32,
                    panel as u32,number,window as u32]);
                out.push(Fact {''')
    return sub(code,'    Facts {\n        nodes: out,','''    answer[0]=out.len() as u32;
    trace::record("facts",&serial,&answer);
    Facts {
        nodes: out,''')

def observe_mounted(s):
    s=sub(s,'        let mut tree = Tree(Vec::new());','''        let mut tree = Tree(Vec::new());
        let mut steps=Vec::new();''')
    s=sub(s,'result = self.add_mounted(p, at, reads, scope, &mut tree);',
        'result = self.add_mounted(p, at, reads, scope, &mut tree, &mut steps, 0);')
    s=sub(s,'        result.map(|_| (tree, read))','''        if result.is_ok() {
            let (nodes,tops)=bridge::mounted(self,&rendered);
            let mut input=vec![self.parent.0,self.first,nodes.len() as u32];
            input.extend(nodes);
            input.extend(tops);
            trace::record("mounted",&input,&steps);
        }
        result.map(|_| (tree, read))''')
    s=sub(s,'        tree: &mut Tree,','''        tree: &mut Tree,
        steps: &mut Vec<u32>,
        above: u32,''')
    s=sub(s,'        let node = &self.mounted[m];','''        steps.extend([m as u32+1,above]);
        let node = &self.mounted[m];''')
    s=sub(s,'self.add_mounted(p, (c, Some(at)), reads, scope, tree)?;',
        'self.add_mounted(p, (c, Some(at)), reads, scope, tree, steps, m as u32+1)?;')
    assert s.count('tree.add_rows(blocks, at, waiting, reset);')==2
    return s.replace('tree.add_rows(blocks, at, waiting, reset);',
        'steps.extend([0,m as u32+1]); tree.add_rows(blocks, at, waiting, reset);')
