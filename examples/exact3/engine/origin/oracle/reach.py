"""Record successful K calls by test without changing the tests or the generated bindings."""
import re
from pathlib import Path

# Perturb a successful result, leaving the real call and trace intact.
wrong={
    'eo_prepare':'u32::MAX','eo_executable':'0',
    'eo_bind':'{ let mut altered=value; altered.paging=3; altered }',
    'eo_index':'false','eo_page':'{ state.requests=99; 0 }','eo_candidate':'u32::MAX',
    'eo_slots':'{ let mut altered=value; altered.primary=u32::MAX; altered }',
    'eo_source':'{ state.status=0; 0 }','eo_account':'false','eo_delivery':'u32::MAX',
    'eo_mint':'0','eo_admit':'u32::MAX','eo_settle':'u32::MAX','eo_reservation':'value+1',
    'eo_shape_id':'value^1','eo_bits':'value^1','eo_position':'0',
    'eo_part_fits':'!value','eo_layout':'value-1','eo_field_kind':'0',
    'eo_catalog':'{ dst[1]^=1; value }','eo_descriptor':'{ dst[1]^=1; value }',
    'eo_record':'u32::MAX','eo_development':'u32::MAX','eo_running':'u32::MAX',
    'eo_style_open':'u32::MAX','eo_style_host':'u64::MAX',
}

# Header and three field triples for the two-key endpoint. The ordinary
# EO_WRONG probes below still challenge the shape on the stock cases.
catalog_words=['id','shape','version','fields','primary_len','primary','secondary',
               'order_len','projection','descending','second_projection','source','prefix','holding']
catalog_words += [f'field_{i}_{name}' for i in range(3) for name in ('number','scalar','nullable')]

def wrap(work):
    source=(work/'abi/origin.rs').read_text()
    code='''#[path="abi/origin.rs"] mod raw;
use raw::ffi::LaserError;
pub use raw::ffi::{EoDoor,EoIssued,EoSlots,EoFlight,EoPage,EoCursor,EoBindings,EoRange,EoSite};
use std::io::Write;
thread_local! {
    static HIT:std::cell::RefCell<std::collections::HashSet<&'static str>>=Default::default();
}
fn skip(entry:&str)->bool {
    static SKIP:std::sync::OnceLock<Option<String>>=std::sync::OnceLock::new();
    SKIP.get_or_init(||std::env::var("EO_SKIP").ok()).as_deref()==Some(entry)
}
fn hit(entry:&'static str) {
    if !HIT.with(|seen|seen.borrow_mut().insert(entry)) {return}
    let Some(dir)=std::env::var_os("EO_OUT") else {return};
    let name=std::env::current_exe().unwrap();
    let key=name.file_name().unwrap().to_str().unwrap();
    let case=std::thread::current();
    let mut file=std::fs::OpenOptions::new().create(true).append(true)
        .open(std::path::Path::new(&dir).join("origin-hits")).unwrap();
    writeln!(file,"{}\\t{}\\t{}",key,case.name().unwrap_or("-"),entry).unwrap();
}
'''
    for signature,fn,args in re.findall(r'^(pub fn (eo_\w+)\(([^)]*)\) -> Result<[^\n]+?\{)',source,re.M):
        actual=','.join(a.split(':')[0].strip() for a in args.split(',') if a)
        code+=f'{signature}\n if skip("{fn}") {{ eprintln!("skipped {fn}"); return Err(LaserError::ContractViolation); }}\n let answer=raw::{fn}({actual}); if answer.is_ok() {{ hit("{fn}") }}\n'
        if fn in ('eo_catalog','eo_descriptor'):
            code+=f''' if let Ok(which)=std::env::var("EO_CATALOG_WORD") {{
    if let Some(index)=which.strip_prefix("{fn}.") {{
        let i=index.parse::<usize>().unwrap();
        let n=answer?;
        assert_eq!(n, {len(catalog_words)});
        match i {{
            4|7=>dst[i]-=1,
            15|18|21=>dst[i]=(dst[i]+1)%5,
            _=>dst[i]^=1,
        }}
        eprintln!("altered {{which}}");
        return Ok(n);
    }}
 }}
'''
        if fn in wrong:
            code+=f' if std::env::var("EO_WRONG").as_deref()==Ok("{fn}") {{ let value=answer?; let changed={wrong[fn]}; eprintln!("changed {fn} {{value:?}} -> {{changed:?}}"); return Ok(changed); }}\n'
        code+=' answer\n}\n'
    (work/'origin-hits').write_text('')
    (work/'calls.rs').write_text(code)

def report(work):
    cases={}
    for row in (work/'origin-hits').read_text().splitlines():
        binary,case,entry=row.split('\t')
        binary=re.sub(r'-[0-9a-f]{16}$','',binary)
        cases.setdefault((binary,case),set()).add(entry)
    rows=['binary\ttest\tentries']
    for (binary,case),entries in sorted(cases.items()):
        rows.append(f"{binary}\t{case}\t{','.join(sorted(entries))}")
    return '\n'.join(rows)+'\n'
