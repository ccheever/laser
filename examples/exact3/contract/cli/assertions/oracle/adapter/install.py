"""Bypass the selected Rust bodies only inside the scratch suite."""
from pathlib import Path
import hashlib, os, subprocess

here=Path(__file__).parent

def splice(source,first,end,part):
    start=source.index(first)
    return source[:start]+(here/part).read_text()+'\n'+source[source.index(end,start):]

def install(work,rust):
    tree=work/'tree'
    assert (tree/'.cli-scratch-copy').exists()
    src=Path('contract/cli/src')
    digest=hashlib.sha256((work/'libcli_k.rlib').read_bytes()).hexdigest()
    def read(name):
        return (rust/src/(name+'.rs')).read_text()
    def write(name,body):
        (tree/src/(name+'.rs')).write_text(body+f'\n// Native library {digest}\n')
    pages=splice(read('route_pages'),'/// Apply validated','fn pages_err','pages.rs')
    pages=pages.replace('BTreeMap, BTreeSet','BTreeMap')
    pages=pages[:pages.index('    // Collect canonical')]+'''
    let mut store = PageStore::new();
    for (i,row) in routes.rows.iter().enumerate() {
        assert_eq!(store.submit(if row.notfound {3} else {0},i,&row.pattern,0,"",&[]),0);
    }
    for rd in &routes.redirects {
        assert_eq!(store.submit(1,0,&rd.from_pattern,0,"",&[]),0);
    }
''' + pages[pages.index('    let mut out:'):]
    pages=pages.replace('let mut page_owners = BTreeMap::new();','')
    pages=pages.replace('if list.len() > MAX_STATIC_PAGES_PER_ROUTE {','''
        let credit = cli_k::cli_page_credit(total_pages.try_into().unwrap(), list.len().try_into().unwrap()).unwrap();
        total_pages = credit as u32 as usize;
        if credit >> 32 == 1 {''')
    pages=pages.replace('total_pages = total_pages.saturating_add(list.len());','')
    pages=pages.replace('if total_pages > MAX_STATIC_PAGES_TOTAL','if credit >> 32 == 2')
    pages=pages.replace('let mut slugs:', '''let owner = routes.rows.iter().position(|r| r.name == item.route_name).unwrap();
        let (kind, variants) = param(param_kind, file);
        let mut slugs:''')
    pages=splice(pages,'            if let Err(msg) = validate_segment','        }\n        out.insert','claims.rs')
    write('route_pages',pages)
    vn=splice(read('vnext'),'pub(crate) fn format_value','fn eval_code','format.rs')
    vn=vn.replace('fn rendered(', (here/'value.rs').read_text()+'\nfn rendered(')
    vn=vn.replace('name == "#locale" || name == "#format"','cli_k::cli_assert_slot(name.as_bytes()).unwrap()')
    vn=vn.replace('self.plan.str(row.name).starts_with("@data_")','cli_k::cli_assert_derive(self.plan.str(row.name).as_bytes()).unwrap()')
    i=vn.index('        if let Some(rhs_code)')
    j=vn.index('    if errors.is_empty()',i)
    vn=vn[:i]+'''        let rhs_val = match item.rhs.map(|code|eval_code(&plan,code,item.span)).transpose() {
            Ok(v) => v,
            Err(e) => { errors.push(e); continue; }
        };
        let message = rendered(&lhs_val,rhs_val.as_ref(),false);
        if !message.is_empty() {
            errors.push(assert_err("assert-failed",message,item.span));
        }
    }
''' +vn[j:]
    vn=splice(vn,'pub fn previews_json','/// Answer','preview.rs')
    vn+='\n'+(here/'preview_input.rs').read_text()
    vn=splice(vn,'fn component_blast_radius','fn collect_ident_refs','why.rs')
    vn+='\n'+(here/'edges.rs').read_text()
    write('vnext',vn)
    sc=read('assert_scenarios')
    sc=splice(sc,"fn format_snapshot","fn value_is_finite","diff.rs")
    sc+="\n"+(here/"slot_bytes.rs").read_text()
    sc=sc.replace("write_slots: Option<&'a mut [Value]>,","transaction: Option<(&'a mut [u32], &'a mut [Value])>,")
    sc=sc.replace("    allowed_writes: Option<&'a [SlotsId]>,","").replace('allowed_writes: None,','')
    sc=sc.replace("write_slots: None,", "transaction: None,")
    sc=sc.replace('        self.read_slots','''        if let Some((state,values))=&self.transaction {
            let handle=cli_k::cli_scenario_read(slot.0,state).unwrap();
            return values.get(handle as usize).cloned().ok_or(Trap::Malformed {pc});
        }
        self.read_slots''')
    sc=sc[:sc.index('        if let Some(allowed)')]+'''        let Some((state,values))=&mut self.transaction else { return Err(Trap::Malformed {pc}) };
        let handle=cli_k::cli_scenario_store(slot.0,state).unwrap();
        if handle==u32::MAX-1 { return Err(Trap::WriteNotDeclared {pc,slot:slot.0}); }
        *values.get_mut(handle as usize).ok_or(Trap::Malformed {pc})?=val;
        Ok(())
''' +sc[sc.index('    }\n}\n\nimpl PureScenario'):]
    sc=splice(sc,'        let saved = self.slots.clone();','    }\n}\n\n/// Evaluate every','action.rs')
    sc=sc.replace('turns += 1;\n                if turns > MAX_ASSERT_TURNS {','''turns = cli_k::cli_eval_scenarios(turns as u32,true).unwrap() as usize;
                if turns == u32::MAX as usize {''')
    sc=sc[:sc.index('fn value_is_finite')]+'''fn value_is_finite(v:&Value)->bool {
        cli_k::cli_value_is_finite(&crate::vnext::prefix(v)).unwrap()
    }

''' +sc[sc.index('fn check_state_invariants'):]
    sc=sc[:sc.index('                        let ok = match (&r.kind')]+'''                        let (kind,lo,hi) = match &r.kind {
                            RefinementKind::Range {min,max} => (1,min.to_bits(),max.to_bits()),
                            RefinementKind::NonEmpty => (2,0,0),
                            _ => (0,0,0),
                        };
                        let ok=cli_k::cli_assert_refinement(&crate::vnext::prefix(val),kind,lo,hi).unwrap()==0;
''' +sc[sc.index('                        if !ok {',sc.index('fn check_state_invariants')):]
    sc=sc.replace('Expr::Ident(n, _) if n == "now"', 'Expr::Ident(n, _) if cli_k::cli_assert_effect(n.as_bytes(),b"",false,false).unwrap()==2')
    i=sc.index('                if matches!(',sc.index('fn check_expr_purity'))
    sc=sc[:i]+'''                if cli_k::cli_assert_effect(n.as_bytes(),b"",true,false).unwrap()==3 '''+sc[sc.index('=>',i):]
    sc=sc.replace('Expr::Ident(n, _) => n == rslot','Expr::Ident(n, _) => cli_k::cli_assert_effect(n.as_bytes(),rslot.as_bytes(),false,true).unwrap()==1')
    sc=sc.replace('Expr::Call(n, _, _) => NAV_VERBS.contains(&n.as_str())','Expr::Call(n, _, _) => cli_k::cli_assert_effect(n.as_bytes(),rslot.as_bytes(),true,true).unwrap()==1')
    sc=sc[:sc.index('const NAV_VERBS')]+sc[sc.index('/// Pure hostless'):]
    sc=sc.replace('    let prefix = format!("{orig}#");','')
    for row,owned in [('d','d.owner.is_some()'),('a','false')]:
        for op,rank in [(' == orig',2),('.starts_with(&prefix)',1)]:
            old=('d.owner.is_none() && ' if row=='d' else '')+f'plan.str({row}.name)'+op
            assert old in sc
            sc=sc.replace(old,f'cli_k::cli_assert_lifted(plan.str({row}.name).as_bytes(),orig.as_bytes(),{owned}).unwrap()=={rank}')
    write('assert_scenarios',sc)
