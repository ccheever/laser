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
    write('vnext',vn)
