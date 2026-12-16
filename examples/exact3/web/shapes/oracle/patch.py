"""Replace a stock expression with a single ABI call in the linked copy.
For harvesting, evaluate the original expression and record its result."""
from pathlib import Path
def emit(capture, op, nums, fields, stock):
    args=f'{op}, {nums}, {fields}'
    if capture:
        return '{ let answer:String={'+stock+'}; crate::observe::record('+args+',&answer); answer }'
    return 'crate::shapes_bridge::emit('+args+')'

def section(s, start, end, make):
    i=s.index(start)
    j=s.index(end,i)
    return s[:i]+make(s[i:j])+s[j:]

def factories(src,capture):
    path=src/'component_factories.rs'
    s=path.read_text()
    def factory(body):
        setup="""let args=[idx,0,def.props.len,has_actions as u32,has_slot as u32];
        """
        if capture:
            return setup+body+"""
        crate::observe::record(22,&args,&[&body],&format!("{name}\\n{}",census.view_functions.bodies.last().unwrap()));
"""
        return setup+"""
        let data=crate::shapes_bridge::emit(22,&args,&[&body]);
        let (name,decl)=data.split_once('\\n').unwrap();
        census.view_functions.bodies.push(decl.into());
        let name=name.to_owned();
"""
    s=section(s,'let mut params = vec!["k"];','    Ok(name)',factory)
    s=s.replace('return Ok(name);','return Ok('+emit(capture,22,'&[idx,1,0,0,0]','&[""]','name')+');')
    def curry(body):
        stock=body.replace('curried_vals.into_iter()', 'curried_vals.iter()')
        if capture:
            stock=stock.replace('let mut inner = call_body;', 'let mut inner = call_body.clone();')
        else:
            stock=''
        common="""let forwarded=plan.component_action_prop(ua.target).map(|(_,i)|i as u32);
        let args=[total_params as u32,forwarded.is_some() as u32,forwarded.unwrap_or(0)];
        let mut fields=vec![if forwarded.is_none(){call_body.as_str()}else{""}];
        fields.extend(curried_vals.iter().map(String::as_str));
        """
        if capture:
            return body[:body.index('let mut inner')]+common+emit(True,21,'&args','&fields',stock[stock.index('let mut inner'):])
        return """let call_body=if plan.component_action_prop(ua.target).is_some(){String::new()}else{
            let mut action_scope=scope.clone();
            action_scope.ordered=true;
            census.action_expression(plan,ua.target,&action_scope,&site)
        };
        """+common+emit(False,21,'&args','&fields','')
    s=section(s,'let call_body =','\n}',curry)
    if not capture:
        s=section(s,'let remaining =','let mut curried_vals',lambda b:'')
        s=section(s,'let key_expr =','let has_props',lambda b:'')
    setup="""let mut values=vec![];
    let mut callbacks=vec![];
    let mut fill=None;
    let mut captures=vec![];
    """
    s=s.replace('let mut call_args = vec![key_expr];',setup+('let mut call_args = vec![key_expr];' if capture else ''))
    for row,arr in [('args','values'),('actions','callbacks')]:
        old='call_args.push(format!("[{}]", '+row+'.join(",")));'
        assert old in s
        s=s.replace(old,(old if capture else '')+f'\n        {arr}={row};')
    def use(body):
        split=body.index('let slot_body =')
        end=body.index('if scope.flat {',split)
        prefix=body[:end].replace('let slot_expr = match','let slot_expr = match' if capture else 'match')
        prefix+='fill=Some(slot_body.clone());\n'
        if capture:
            prefix+=body[end:body.index('    Ok(format!')].replace('let mut params = vec!["k".to_owned()];','captures=env.clone(); let mut params = vec!["k".to_owned()];')
        else:
            prefix+='if scope.flat {captures=crate::shapes::environment(plan,scope);} },None=>() } }\n'
        prefix+="""
    let count=census.view_functions.bodies.len();
    let helper=fill.is_some()&&scope.flat;
    let args=[u.def.0,use_id.0,scope.qualified_keys as u32,has_props as u32,has_actions as u32,has_slot as u32,
        fill.is_some() as u32,scope.flat as u32 | ((((count-OFFSET) as u64 >> 32) as u32)<<1),(count-OFFSET) as u32,values.len() as u32,callbacks.len() as u32];
    let mut fields=vec![fill.as_deref().unwrap_or("")];
    fields.extend(values.iter().chain(&callbacks).chain(&captures).map(String::as_str));
""".replace('OFFSET','helper as usize' if capture else '0')
        if capture:
            return prefix+"""let result=format!("...{factory}({})", call_args.join(","));
    let out=if helper {
        let decl=census.view_functions.bodies.last().unwrap();
        format!("1{:010}{decl}{result}",decl.len())
    }else{format!("0{result}")};
    crate::observe::record(23,&args,&fields,&out);
    Ok(result)"""
        return prefix+"""let out=crate::shapes_bridge::emit(23,&args,&fields);
    let mut rest=&out[1..];
    if out.starts_with('1') {
        let (body,next)=crate::shapes_bridge::frame(rest);
        census.view_functions.bodies.push(body.into());
        rest=next;
    }
    Ok(rest.into())"""
    s=section(s,'if has_slot {\n        let slot_expr','\n}',use)
    def style(body):
        prefix="""let mode=match printer {Printer::Px=>1,Printer::Length=>2,Printer::Percent=>3,Printer::Number=>4,_=>unreachable!()};
        let args=[1,mode,crate::bindings::styles::numeric(b).is_some() as u32,reads_numeric_prop as u32];
        """
        return prefix+'let expr='+emit(capture,20,'&args','&[prop,&value]',body[len('let expr = '):].strip().rstrip(';'))+';\n'
    s=section(s,'let expr = match printer','    Ok(Some(expr))',style)
    if not capture:
        s=section(s,'    if scope.component_def.is_none()', '\n}',lambda _:Path('oracle/adapter/style-request.rs').read_text())
        s=section(s,'fn def_has_slot(', '\n}',lambda _: """fn layout(plan:&Plan, id:ComponentDefsId, scope:&Scope, census:&Census)->String{
            let def=plan.component_def(id);
            let df=plan.def_frame(id);
            let mut facts=vec![id.0,census.emitted_component_defs.contains(&id.0) as u32,def.props.len,
                df.map_or(0,|f|f.action_props.len),scope.instances as u32,df.map_or(0,|f|f.slots.len)];
            facts.extend(plan.component_slots.iter().map(|s|s.def.0));
            crate::shapes_bridge::emit(24,&facts,&[])""")
        s=section(s,'let name = format!("_c{idx}");','    let carrier_region',lambda _: """let layout=layout(plan,def_id,scope,census);
        if layout.starts_with('H'){
            return Ok(crate::shapes_bridge::emit(22,&[idx,1,0,0,0],&[""]));
        }
        census.emitted_component_defs.insert(idx);
        let def=plan.component_def(def_id);
        let has_actions=layout.as_bytes()[2]==b'1';
        let has_slot=layout.as_bytes()[3]==b'1';
        """)
        s=section(s,'def_scope.instances =',';',lambda _:"def_scope.instances=layout.as_bytes()[4]==b'1'")
        s=section(s,'let has_props = def.props.len > 0;','let mut values=',lambda _: """let layout=layout(plan,u.def,scope,census);
        let has_props=layout.as_bytes()[1]==b'1';
        let has_actions=layout.as_bytes()[2]==b'1';
        let has_slot=layout.as_bytes()[3]==b'1';
        """)
        s=s.replace('let def = plan.component_def(u.def);','').replace('let df = plan.def_frame(u.def);','').replace('let factory = ensure_factory','ensure_factory')
        s=section(s,"if !name.starts_with('@')", "\n        }",lambda _: """let mut a=[crate::active::numeric(plan,param.ty) as u32,0,0];
            let mut decision=crate::shapes_bridge::emit(26,&a,&[name,&val]);
            if decision=="Q"{
                a[1]=1;
                a[2]=crate::resource::guarded(plan,Some(expr)) as u32;
                decision=crate::shapes_bridge::emit(26,&a,&[name,&val]);
            }
            if decision.starts_with('F'){plan.facts.expr_finite.set(true);}
            val=decision[1..].into();""")
        for tag,site,idx,ci in [(0,'format!("use:{}:{i}", use_id.0)','i','0'),(1,'format!("use_action:{}:{index}", use_id.0)','index','0'),(2,'format!("{site}:c{ci}")','index','ci')]:
            assert site in s
            s=s.replace(site,f'crate::shapes_bridge::emit(27,&[{tag},use_id.0,{idx} as u32,{ci} as u32],&[])')
        s=section(s,'if has_props {','    let count=census.view_functions',lambda _:Path('oracle/adapter/use.rs').read_text())
        def ordered(body):
            request="""let forwarded=plan.component_action_prop(ua.target).map(|(_,i)|i as u32);
            let args=[1,ua.curried.len,forwarded.is_some() as u32,0,0,0,0,0];
            let mut call_body=String::new();
            let mut args_iter=ua.curried.iter();
            for event in crate::shapes_bridge::emit(28,&args,&[]).bytes(){
                match event {
                    b'N'=>(),
                    b'T'=>{let mut ordered=scope.clone();ordered.ordered=true;
                          call_body=census.action_expression(plan,ua.target,&ordered,&site);},
                    b'C'=>{
                        let ci=curried_vals.len();
                        let arg_id=args_iter.next().unwrap();
            """
            return request+body[body.index('let expr: Code'):body.index('curried_vals.push(val);')]+"""curried_vals.push(val);
                    },
                    _=>unreachable!()
                }
            }
            """
        s=section(s,'for (ci, arg_id)','let args=[total_params',ordered)
        s=s.replace('if forwarded.is_none(){call_body.as_str()}else{""}','call_body.as_str()')
    else:
        i=s.index("if !name.starts_with('@')")
        code=s[i:s.index('\n        }',i)].replace('crate::active::numeric(plan, param.ty)','numeric').replace('crate::resource::guarded(plan, Some(expr))','{ queried=true; arithmetic }').replace('plan.facts.expr_finite.set(true);','finite=true;')
        s+='\n'+Path('oracle/argument.rs').read_text().replace('// ORIGINAL',code)
    path.write_text(s)

def markup(src,capture):
    path=src/'markup.rs'
    s=path.read_text()
    table=Path('oracle/adapter/pieces.rs').read_text().replace('exact_markdown::','crate::shapes_markdown::')
    if capture:
        s=s.replace('fn parse(source:', 'fn stock_parse(source:')
        i=s.index('        if atom.is_some()')
        j=s.index('        let mut style',i)
        a=s.index('        let trimmed_href =')
        b=s.index('        let make =',a)
        # Run the original atom guard and URL predicate on independent service completions.
        probe=s[i:j].replace('atom.is_some()', 'atom')+s[a:b].replace('role == exact_markdown::Role::Link','is_link').replace('crate::sanitize::admit_url_scheme(&href, crate::sanitize::UrlSink::Href, &[])\n                .is_ok()', 'admitted')
        probe=probe[:probe.index('url::Url::parse')]+probe[probe.index('matches!(u.scheme()'):].replace('u.scheme()', 'scheme').replace('"));','");')
        s+='\n'+Path("oracle/stock-pieces.rs").read_text()+'\n'+Path('oracle/content.rs').read_text().replace('// STOCK LINK',probe)
    else:
        s=s[:s.index('struct Node {')]+s[s.index('pub(crate) fn content'):s.index('fn parse(source:')]
        s+=table.replace('shapes_bridge::emit(','shapes_bridge::observed_emit(')+'\n'+Path('oracle/adapter/content.rs').read_text()
    path.write_text(s)

def rows(src,capture):
    path=src/'markup-row.rs'
    s=path.read_text()
    from bake import bake,authored
    s=authored(bake(s,capture),capture)
    def projection(body):
        facts="""let steps=ops(plan,code).collect::<Vec<_>>();
        let mut args=vec![];
        for op in &steps {
            args.extend([match op.op {Opcode::Field=>1,Opcode::Return=>2,_=>0},op.args[0] as u32]);
        }
        """
        if capture:
            return facts+"""let out=(||{"""+body+"""})();
            let result=out.as_ref().map(|(_,v)| {
                let mut s=String::from("P");
                for n in v { s.push_str(&format!(",{n}")); }
                s
            }).unwrap_or_default();
            crate::observe::record(40,&args,&[],&result);
            out"""
        return facts+"""let result=crate::shapes_bridge::emit(40,&args,&[]);
        if result.is_empty(){return None}
        Some((steps.into_iter().next()?,result.split(',').skip(1).map(|n|n.parse().unwrap()).collect()))"""
    s=section(s,'let mut steps = ops(plan, code).peekable();','\n}',projection)
    start=s.index('fn inspect(\n    plan:')
    at=s.index('let (first, field)',start)
    end=s.index('\n}',at)
    body=Path('oracle/adapter/row.rs').read_text()
    if capture:
        frame=s[at:s.index('    let code = loop_row.subject;',at)]
        first="""let selected=(||->Result<RegionsId,String>{"""+frame+"""Ok(region)})();
        let reply=match &selected {Ok(id)=>format!("R{}",id.0),Err(e)=>format!("E{e}")};
        crate::observe::record(41,&facts,&[],&reply);
        let region=selected?;"""
        last="""let result=stock_inspect(plan,site,text,arm,authored);
        let answer=match &result {
            Ok(r)=>if r.live_only {"L".to_owned()} else {"B".to_owned()},
            Err(e)=>format!("E{e}")
        };
        crate::observe::record(42,&args,&[&reason,name],&answer);
        result"""
    else:
        first="""let reply=crate::shapes_bridge::emit(41,&facts,&[]);
        if let Some(e)=reply.strip_prefix('E'){return Err(e.to_owned())}
        let region=RegionsId(reply[1..].parse().unwrap());"""
        last="""let result=crate::shapes_bridge::emit(42,&args,&[&reason,name]);
        if let Some(e)=result.strip_prefix('E'){return Err(e.to_owned())}
        Ok(Reader{live_only:result=="L",region,key:key.unwrap().1,field:projection.unwrap().1,
            resource:plan.resources[index].name,text})"""
    stock=s[start:end+2].replace('fn inspect(', 'fn stock_inspect(') if capture else ''
    s=s[:at]+body.replace('// FRAME',first).replace('// RESULT',last)+'}\n'+stock+s[end+2:]
    s=section(s,'format!("Row Markdown {reason}', ';\n    let mut diagnostic',lambda b:emit(capture,43,'&[0]','&[reason]',b))
    s=section(s,'"`markup=',',\n        "Keep Markdown',lambda b:emit(capture,43,'&[1]','&[""]',b+'.to_owned()'))
    def tables(body):
        return """let ids=selected.iter().copied().collect::<Vec<_>>();
        let fields=ids.iter().map(|r|bake.subjects[r].as_str()).collect::<Vec<_>>();
        """+emit(capture,44,'&ids','&fields',body)
    s=section(s,'selected\n        .into_iter()', '\n}',tables)
    path.write_text(s)

def shapes(src,capture):
    path=src/'shapes.rs'
    s=path.read_text()
    from column import column,link_records
    s=column(s,capture)
    if not capture: s=link_records(s)
    if not capture:
        s=section(s,'if !selected(plan) && !plan.facts.flat_view.get()', '\n}',lambda _: """let answer=crate::shapes_bridge::emit(61,&[selected(plan) as u32,plan.facts.flat_view.get() as u32,scoped as u32],&[&runtime]);
        if answer.starts_with('E'){Err(answer[1..].into())}else{Ok(answer[1..].into())}""")
    def hooks(body):
        pre="""let mut fields=vec![runtime.as_str()];
        for &(a,b) in rows {fields.extend([a,b]);}
        """
        if capture:
            return pre+'let result='+body.replace('try_fold(runtime,','try_fold(runtime.clone(),')+""";
        let answer=match &result {Ok(v)=>format!("O{v}"),Err(v)=>format!("E{v}")};
        crate::observe::record(50,&[],&fields,&answer);
        result"""
        return pre+"""let data=crate::shapes_bridge::emit(50,&[],&fields);
        if data.starts_with('E'){Err(data[1..].into())}else{Ok(data[1..].into())}"""
    s=section(s,'rows.iter().try_fold(runtime,','\n}',hooks)
    def groups(body):
        start=body.index('let mut siblings:')
        stop=body.index('        for rows in siblings.')
        pre=body[:start]+"""let mut args=vec![1u32];
        let mut candidates=vec![];
        let mut properties=vec![];
        for (id,n) in plan.nodes.iter().enumerate().filter(|(_,n)|n.node_type==NodeType::View as u8 && crate::regions::included(plan,n.parent,n.arm)) {
            if let Some(row)=column(plan,census,id) {
                args.extend([n.parent.map_or(0,|p|p.0+1),n.arm.map_or(0,|a|a.0+1),n.order as u32,in_list(plan,n.parent,n.arm) as u32,
                    row.key.stringify as u32,row.key.action.0,row.key.fast as u32]);
                let facts=row.key.properties.iter().map(|(level,kind,id,v)|(*level,*kind as u32,*id,v.is_some(),v)).collect::<Vec<_>>();
                properties.push(serde_json::to_string(&facts).unwrap());
                candidates.push(row);
            }
        }
        let fields=properties.iter().map(String::as_str).collect::<Vec<_>>();
        """
        if capture:
            return pre+body[start:].rstrip().removesuffix('out')+""";
        let mut answer=String::new();
        for group in &out.groups {
            for (i,r) in group.iter().enumerate() {
                if i!=0 {answer.push(',')}
                let pos=candidates.iter().position(|c|&c.record==r).unwrap();
                answer.push_str(&pos.to_string());
            }
            answer.push(';');
        }
        crate::observe::record(51,&args,&fields,&answer);
        for row in &candidates { args.extend(row.nodes.map(|x|x as u32)); }
        answer.push('|');
        for (id,s) in &out.sites {
            let flags=s.first as u32 + 2*s.fast as u32 + 4*s.stringify as u32;
            answer.push_str(&format!("{id},{},{},{flags};",s.level,s.group));
        }
        crate::observe::record(62,&args,&fields,&answer);
        out"""
        return body[:start]+Path('oracle/adapter/candidates.rs').read_text()+Path('oracle/adapter/sites.rs').read_text()
    if not capture:
        s=section(s,'fn in_list(', '\nconst KEPT:',lambda _:Path('oracle/adapter/ancestry.rs').read_text())
        s=s.replace('sites: BTreeMap<usize, Site>', 'sites: Vec<(usize, Site)>')
        s=s.replace('self.sites.get(&id).copied()', 'self.sites.binary_search_by_key(&id, |row|row.0).ok().map(|i|self.sites[i].1)')
    s=section(s,'let mut out = Self::default();','\n    }',groups)
    for name in ['data','runtime']:
        # The source lint requires the publication guard at the HTML sink.
        if name=='data' and not capture: continue
        def runtime(body):
            tag=name=='runtime'
            pre="""let raw=if self.groups.is_empty(){String::new()}else{self.group_data()};
            let mut fields=vec![raw.as_str()];
            """
            if tag and not capture:
                return """let groups=if self.groups.is_empty(){String::new()}else{self.group_data()};
                let mut args=vec![1,inline as u32,slots as u32];
                args.extend(self.sites.iter().map(|(_,s)|s.fast as u32));
                crate::shapes_bridge::observed_emit(73,&args,&[&self.bodies.borrow(),&groups]).into_string()"""
            if tag:
                pre+="""let mut args=vec![1,inline as u32,slots as u32,self.sites.iter().any(|(_,s)|s.fast) as u32];
                let bodies=self.bodies.borrow();
                for ((_,body),idx) in bodies.iter(){args.push(*idx as u32);fields.push(body);}
                """
            else:
                pre+='let args=[0,0,0,0];'
            return pre+emit(capture,52,'&args','&fields','(||->String{'+body+'})()')
        at=s.index('pub fn '+name+'(')
        i=s.index('if self.groups.is_empty()',at)
        j=s.index('\n    }',i)
        s=s[:i]+runtime(s[i:j])+s[j:]
    path.write_text(s)

def views(src,capture):
    path=src/'shapes.rs'
    s=path.read_text()
    if capture:
        s+='\n'+Path('oracle/shape-cases.rs').read_text()
    else:
        s=section(s,'let prefix = template.as_ref()', '\n    }',lambda _: """let data=crate::shapes_bridge::emit(2,&[self.bodies.len() as u32,template.is_some() as u32],&[value]);
            let (name,decl)=data[1..].split_once('\\n').unwrap();
            if data.starts_with('T'){template.unwrap().push_str(decl);}
            self.bodies.push(decl.into());
            name.into()""")
        i=s.index('self.bodies',s.index('pub fn declare_named('))
        s=s[:i]+"""let decl=crate::shapes_bridge::emit(3,&[],&[name,params,body]);
        self.bodies.push(decl);"""+s[s.index('\n    }',i):]
        s=section(s,'if !self.retained {','\n    }',lambda _: """let data=crate::shapes_bridge::emit(4,&[1+self.retained as u32],&[]);
        if data.starts_with('D'){
            self.bodies.push(crate::tokens::retained(true));
            self.retained=true;
        }
        static NAME:std::sync::OnceLock<String>=std::sync::OnceLock::new();
        NAME.get_or_init(||data[1..].to_owned()).as_str()""")
        s=s.replace('std::mem::take(self).bodies.concat()',"""let batch=std::mem::take(self);
        crate::shapes_bridge::emit(4,&[0],&batch.bodies.iter().map(String::as_str).collect::<Vec<_>>())""")
        s=s.replace('bodies: RefCell<BTreeMap<(Option<exact_plan::ActionsId>, String), usize>>',
                    'bodies: RefCell<String>')
        s=section(s,'let mut bodies = self.bodies.borrow_mut();','\n    }',
                  lambda _:Path('oracle/adapter/intern.rs').read_text())
    def env(body):
        pre="""let values=scope.values(plan);
        let fields=values.iter().map(String::as_str).collect::<Vec<_>>();
        let args=[scope.component_def.is_some() as u32,scope.component_def.map_or(0,|x|x.2 as u32),
            scope.component_def_has_actions as u32,scope.component_def_has_slot as u32,
            crate::routes::joined(plan) as u32,crate::expr::indexed(plan) as u32];
        """
        if capture:
            return pre+'let out:Vec<String>=(||{'+body+"""})();
            let answer=out.iter().map(|s|format!("{:010}{s}",s.len())).collect::<String>();
            crate::observe::record(53,&args,&fields,&answer);
            out"""
        return pre+"""let answer=crate::shapes_bridge::emit(53,&args,&fields);
        let mut result=vec![];
        let mut tail=answer.as_str();
        while !tail.is_empty(){
            let n=tail[..10].parse::<usize>().unwrap();
            result.push(tail[10..10+n].to_owned());
            tail=&tail[10+n..];
        }
        result"""
    s=section(s,'if let Some((_, _, len, _)) = scope.component_def', '\n}',env)
    def inputs(body):
        return """let names=environment(plan,scope);
        let fields=deps.iter().chain(&names).map(String::as_str).collect::<Vec<_>>();
        """+emit(capture,54,'&[scope.flat as u32,deps.len() as u32]','&fields','let mut deps=deps.clone();'+body)
    s=section(s,'if scope.flat {\n        deps.', '\n}',inputs)
    s=section(s,'match environment(plan, scope).as_slice()', '\n}',lambda body:
        'let names=environment(plan,scope);'+emit(capture,55,'&[]','&names.iter().map(String::as_str).collect::<Vec<_>>()',body))
    def reader(body,flag):
        first='expr,flag' if flag else 'body,""'
        setup=f"""let env=environment(plan,scope);
        let mut fields=vec![{first}];
        fields.extend(env.iter().map(String::as_str));
        let start=self.bodies.len();
        let args=[start as u32,{int(flag)}];
        """
        if capture:
            return setup+'let name=(||{'+body+"""})();
            crate::observe::record(56,&args,&fields,&self.bodies[start]);
            name"""
        return setup+"""let text=crate::shapes_bridge::emit(56,&args,&fields);
        self.bodies.push(text);
        format!("j{start}")"""
    for method,flag in [('compute',False),('read_with',True)]:
        i=s.index('let env = environment(',s.index('pub fn '+method+'('))
        j=s.index('\n    }',i)
        s=s[:i]+reader(s[i:j],flag)+s[j:]
    def action(body):
        stock=body[:body.index('self.function(')]+body[body.index('format!(\n'):body.rindex(',\n        )')]
        return 'self.function(Some(handler.action),'+emit(capture,57,'&[handler.args.len,(handler.event==exact_plan::EventKind::Hover) as u32]','&[body,mode_arg]',stock)+')'
    s=section(s,'let params = (0..handler.args.len)','\n    }',action)
    def row(body):
        pre="""let args=[site.level as u32,site.first as u32,site.group as u32,site.fast as u32];
        """
        if capture:
            body=body.replace('let version = self.function','let version = self.function').replace('format!("leaf(', 'saved=version.clone();format!("leaf(')
            return pre+"""let mut saved=String::new();
            let result=(||{"""+body+"""})();
            crate::observe::record(58,&args,&[&func,&saved],result.as_deref().unwrap_or(""));
            result"""
        return pre+"""let version=if site.fast&&site.level==2 {self.function(None,"(s){return [shapeSlot(s[5])]}".into())}else{String::new()};
        let data=crate::shapes_bridge::emit(58,&args,&[&func,&version]);
        (!data.is_empty()).then_some(data)"""
    s=section(s,'let at = site.level;', '\n    }',row)
    s=section(s,'let value = if site.stringify','        format!("kept(\'binding:',lambda b:
        'let read=self.function(None,'+emit(capture,59,'&[site.stringify as u32,dev as u32]','&[]',b[:b.index('let read =')]+'format!("(s,k,env){{{count}return {value}}}")')+');\n')
    path.write_text(s)

def bindings(src,capture):
    path=src/'markup.rs'
    s=path.read_text()
    def select(body):
        pre="""let rows=plan.node(site).bindings.iter().map(|i|plan.binding(i)).collect::<Vec<_>>();
        let mut args=vec![0,BindingKind::Prop as u32,PropId::Markup as u32,PropId::Text as u32];
        for b in &rows {args.extend([b.kind as u32,b.id as u32]);}
        """
        if capture:
            return pre+"""let found=rows.iter().position(|b|b.kind==BindingKind::Prop && b.id==PropId::Markup as u16);
            let index=found.map(|i|i.to_string()).unwrap_or_default();
            crate::observe::record(31,&args,&[""],&index);
            let result=(||->Result<Option<exact_plan::BindingsRow>,String>{"""+body+"""})();
            if let Some(i)=found {
                if let Ok(v)=crate::lowering::lower(plan,rows[i].expr) {
                    let name=if let Expr::Text(t)=v.value{t}else{String::new()};
                    args[0]=1;
                    let answer=match &result {
                        Err(e)=>format!("E{e}"),
                        Ok(Some(_))=>rows.iter().position(|b|b.kind==BindingKind::Prop && b.id==PropId::Text as u16).unwrap().to_string(),
                        _=>unreachable!()
                    };
                    crate::observe::record(31,&args,&[&name],&answer);
                }
            }
            result"""
        return pre+"""let reader=crate::shapes_bridge::emit(31,&args,&[""]);
        if reader.is_empty(){return Ok(None)}
        let lower=crate::lowering::lower(plan,rows[reader.parse::<usize>().unwrap()].expr)?;
        let name=if let Expr::Text(t)=lower.value{t}else{String::new()};
        args[0]=1;
        let result=crate::shapes_bridge::emit(31,&args,&[&name]);
        if let Some(reason)=result.strip_prefix('E'){return Err(reason.to_owned())}
        Ok(Some(rows.into_iter().nth(result.parse().unwrap()).unwrap()))"""
    s=section(s,'let binding = |prop|','\n}',select)
    def fixed(body):
        pre="""let (kind,value)=match crate::lowering::lower(plan,code){
            Ok(crate::lowering::Body{value:Expr::Text(text),..})=>(1,text),
            Err(e)=>(2,e),
            _=>(0,String::new())
        };
        let fixed=if kind==1 {None}else{crate::bindings::fixed_value(plan,code)};
        let text=fixed.as_ref().and_then(|v|v.as_str());
        let args=[kind,if text.is_some(){1}else if fixed.is_some(){2}else{0}];
        let fields=[value.as_str(),text.unwrap_or("")];
        """
        if capture:
            return pre+'let out=(||{'+body+"""})();
            let result=match &out {Ok(Some(t))=>format!("T{t}"),Err(e)=>format!("E{e}"),_=>"N".into()};
            crate::observe::record(32,&args,&fields,&result);
            out"""
        return pre+"""let result=crate::shapes_bridge::emit(32,&args,&fields);
        match result.as_bytes()[0] {b'E'=>Err(result[1..].into()),b'T'=>Ok(Some(result[1..].into())),_=>Ok(None)}"""
    s=section(s,'match crate::lowering::lower(plan, code) {','\n}',fixed)
    path.write_text(s)
