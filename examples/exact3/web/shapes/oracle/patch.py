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
        fill.is_some() as u32,scope.flat as u32,(count-OFFSET) as u32,values.len() as u32,callbacks.len() as u32];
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
    let mut at=1;
    if out.starts_with('1') {
        at=11+out[1..11].parse::<usize>().unwrap();
        census.view_functions.bodies.push(out[11..at].into());
    }
    Ok(out[at..].into())"""
    s=section(s,'if has_slot {\n        let slot_expr','\n}',use)
    def style(body):
        prefix="""let mode=match printer {Printer::Px=>1,Printer::Length=>2,Printer::Percent=>3,Printer::Number=>4,_=>unreachable!()};
        let args=[1,mode,crate::bindings::styles::numeric(b).is_some() as u32,reads_numeric_prop as u32];
        """
        return prefix+'let expr='+emit(capture,20,'&args','&[prop,&value]',body[len('let expr = '):].strip().rstrip(';'))+';\n'
    s=section(s,'let expr = match printer','    Ok(Some(expr))',style)
    path.write_text(s)

def markup(src,capture):
    path=src/'markup.rs'
    s=path.read_text()
    table=Path('oracle/adapter/pieces.rs').read_text()
    if capture:
        s=s.replace('fn parse(source:', 'fn stock_parse(source:')
        s+='\n'+table+'\n'+Path('oracle/content.rs').read_text()
    else:
        s=s[:s.index('struct Node {')]+s[s.index('pub(crate) fn content'):s.index('fn parse(source:')]
        s+=table.replace('exact_markdown::','crate::shapes_markdown::')+'\n'+Path('oracle/adapter/content.rs').read_text()
    path.write_text(s)

def rows(src,capture):
    path=src/'markup-row.rs'
    s=path.read_text()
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
    s=section(s,'"`markup=',',\n        "Keep Markdown',lambda b:emit(capture,43,'&[1]','&[""]',b))
    def tables(body):
        return """let ids=selected.iter().copied().collect::<Vec<_>>();
        let fields=ids.iter().map(|r|bake.subjects[r].as_str()).collect::<Vec<_>>();
        """+emit(capture,44,'&ids','&fields',body)
    s=section(s,'selected\n        .into_iter()', '\n}',tables)
    path.write_text(s)
