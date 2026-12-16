"""Derive the test inventory from calls in the installed Rust adapter."""
import re
from pathlib import Path

here=Path(__file__).resolve().parent

def sites(src):
    found={}
    for path in src.rglob("*.rs"):
        text=path.read_text()
        for match in re.finditer(r"(?:\b(?:jobs_k::ffi|k|layout_k)::|\.)(la_\w+)\s*\(",text):
            line=text.count("\n",0,match.start())+1
            site=f"{path.name}:{line}"
            callers=found.setdefault(match[1],set())
            assert site not in callers,(match[1],site)
            callers.add(site)
    return found

def entries(src):
    calls=set(sites(src))
    required=set(re.findall(r"^pub fn (la_jobs_\w+)\(",(here/"exports.lsrk").read_text(),re.M))
    assert required<=calls, sorted(required-calls)
    return calls

def instrument(source,names):
    seen=set()
    def bind(m):
        name,params,ty=m.groups()
        if name not in names: return m[0]
        assert name not in seen
        seen.add(name)
        owner=params.startswith("&mut self, ")
        args=[p.split(":")[0] for p in params.split(", ") if p and p!="&mut self"]
        fmt=' '.join('{'+p+':?}' for p in args)
        prefix=f'''
    let site=std::panic::Location::caller();
    let challenge=crate::witness::enter("{name}",site,||format!("{fmt}"));
    let audit_mode=challenge.as_str();
'''
        if ty=="()":
            field,=re.findall(r"(\w+): &mut \[u64\]",params)
            poison=f'{field}.fill(value);'
            ret='()'
            output=f'format!("{{{field}:?}}")'
            mask=f'{field}.copy_from_slice(&answer.trim_matches(&[\'[\',\']\'][..]).split(", ").map(|v|v.parse::<u64>().unwrap()).collect::<Vec<_>>());'
        else:
            val='value!=0' if ty=='bool' else 'value as '+ty
            poison=f'out_ret={val};'
            ret='out_ret'
            output='out_ret.to_string()'
            mask='out_ret=answer.parse().unwrap();'
        # The audit's S1 is a real Rust recomputation. Other low-level
        # operations have a frozen Rust test response in routes.tsv.
        if name=="la_jobs_cache":
            mask="out_ret=if !standing || same {1} else if text.len()<=65536 && text==cached {2} else {0};"
        early='''    if audit_mode=="skip" {
        let value=std::env::var("LA_JOBS_VALUE").unwrap().parse::<u64>().unwrap();
        '''+poison.replace("out_ret=","let out_ret=")+''' return Ok('''+ret+''');
    }
'''
        after=f'''
    crate::witness::record("{name}", site);
    if !audit_mode.is_empty() {{
        eprintln!("JOB-RETURN {name} {{}}",{output});
        if audit_mode=="discard" || audit_mode=="mask" {{
            let value=std::env::var("LA_JOBS_VALUE").unwrap().parse::<u64>().unwrap();
            {poison}
            if audit_mode=="discard" {{ return Ok({ret}); }}
            eprintln!("JOB-MASK {{}}",{output});
            let _answer=std::env::var("LA_JOBS_ANSWER").unwrap();
            {mask.replace("answer","_answer")}
        }}
    }}'''
        if owner:
            # The generated owner checks the status in the upper word
            # before returning the lower u32. Challenge only that reply.
            body=m[0].replace(" {\n"," {\n"+prefix+early,1)
            return "#[track_caller]\n"+body.replace("Ok(pair as u32)", "let mut out_ret=pair as u32;"+after+"\n        Ok(out_ret)")
        return "#[track_caller]\n"+m[0].replace(" {\n"," {\n"+prefix+early,1).replace("LaserError::from_status(st)?;","LaserError::from_status(st)?;"+after)
    pattern=r"(?ms)^pub fn (la_\w+)\(([^\n]*)\) -> Result<([\w()]+), LaserError> \{\n(?:(?!^\}).)*?LaserError::from_status\(st\)\?;"
    result=re.sub(pattern,bind,source)
    pattern=r"(?ms)^    pub fn r#(la_\w+)\(([^\n]*)\) -> Result<(u32), Error> \{\n(?:(?!^    \}).)*?status\(\(pair >> 32\) as u32\)\?;\n        Ok\(pair as u32\)"
    result=re.sub(pattern,bind,result)
    assert seen==names, sorted(names-seen)
    return result+"\n"+(here/"witness.rs").read_text()
