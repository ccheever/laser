"""Install the shared view at the original plan lifetimes in the private test crate."""


def install(src):
    def patch(before, after):
        nonlocal src
        assert src.count(before)==1, before
        src=src.replace(before,after)

    patch('    probe\n        .nodes','    let table=view(plan);\n    probe\n        .nodes')
    patch('sensitive(&probe, site, &node)', 'sensitive(&table, &probe, site, &node)')
    patch("fn credential<'p>(", "fn credential_in_view<'p>(table: &View,")
    patch('    let probe = OnceCell::new();','    let table=view(raw);\n    let probe = OnceCell::new();')
    patch('credential(raw, &probe, site, &node)', 'credential_in_view(&table,raw,&probe,site,&node)')
    patch('props::binding(raw, site, id).is_some_and(|binding| {',
          'property_row(table,raw,site,id).is_some_and(|(binding,literal)| {')
    patch('if let Some(value) = crate::routes::split::literal_value(raw, binding.expr) {\n                return test(value);',
          'if literal!=NONE { return test(raw.str(exact_plan::StrId(literal)));')
    patch('struct Graph {','struct Graph {\n    table:View,')
    begin=src.index('        let mut next = clean + 1;')
    end=src.index('            edges: vec!',begin)
    patch(src[begin:end],'''        let table=view(plan);
        let mut frames=vec![0;plan.actions.len()*2];
        let next:usize=crate::derives_k::web_derives_frames(&table.actions,clean.try_into().unwrap(),&mut frames)
            .unwrap().try_into().expect("invalid action frame");
        let actions=frames.chunks_exact(2).map(|row| Action {
            params:row[0] as usize,frame:row[1] as usize,captures:BTreeMap::new(),
        }).collect();
        let mut graph=Self {
            table,
''')
    patch('for handler in node.handlers.iter().map(|id| plan.handler(id)) {\n                let action = handler.action.0 as usize;',
          '''for id in node.handlers.iter() {
                let [action,first,count]=handler_row(&self.table,id.0);
                let action=action as usize;''')
    patch('for (i, arg) in handler.args.iter().enumerate() {\n                    let value = self.code(plan, plan.arg(arg).expr,',
          '''for i in 0..count as usize {
                    let value = self.code(plan, plan.args[first as usize+i].expr,''')
    patch('if let Some(binding) = props::binding(plan, site, property)',
          'if let Some((binding,_))=property_row(&self.table,plan,site,property)')
    patch('if plan.action(action).params.len != 0 {','if params!=frame {')
    return src+'''
#[cfg(test)]
fn credential<'p>(raw: &'p exact_plan::Plan, probe: &OnceCell<Plan<'p>>, site: usize, node: &exact_plan::NodesRow) -> bool {
    credential_in_view(&view(raw), raw, probe, site, node)
}
'''
