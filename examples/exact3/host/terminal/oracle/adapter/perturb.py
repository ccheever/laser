"""Perturb a successful K call inside the real crate. Never alter a Rust test."""
import os
import re
import subprocess

# A zero/unchanged result is often the normal answer. Use an alternate
# value for these operations, including guard and refusal paths.
changes = dict(
    grid_cell_rect_overflows="true", grid_intersect_fault="1", pointer_overflows="true",
    grid_url="u64::MAX", image_cache="u32::MAX", inline_cursor="u64::MAX",
    inline_history="u64::MAX", inline_pending="0x300000000", reload_keys="u32::MAX", surface_frame="3",
    measure_offer="0x300000001", paint_color="0x1258a9", host_scroll="901.25",
    vt_queries="out_ret+2", vt_collect="1u64<<32", vt_since="u32::MAX",
)

def inject(src,match,call):
    name=match[1]
    before=src[:match.start()].rsplit("pub fn "+name+"(",1)[1].split(") ->",1)[0]
    outputs=re.findall(r'(\w+): &mut \[',before)
    change=changes.get(name[5:])
    save=restore=""
    # Undo edits as well as the scalar return for default-result faults.
    if change is None:
        for v in outputs:
            save+=f"let saved_{v}=alter.then(|| {v}.to_vec());\n"
            restore+=f"{v}.copy_from_slice(&saved_{v}.unwrap());\n"
    return f'''
    let alter=super::selected("{name}");
    {save}
    {{ {call} }}
    if alter {{
        static MARK:std::sync::Once=std::sync::Once::new();
        MARK.call_once(|| std::fs::write(std::env::var_os("TERM_CHANGED").unwrap(),"{name}").unwrap());
        {restore}
        out_ret={change or 'Default::default()'};
    }}
'''

support='''
fn selected(name:&str)->bool {
    static TARGET:std::sync::OnceLock<String>=std::sync::OnceLock::new();
    TARGET.get_or_init(||std::env::var("TERM_PERTURB").unwrap_or_default())==name
}
pub(crate) fn observe(name:&str, value:impl std::fmt::Debug) {
    static WATCH:std::sync::OnceLock<String>=std::sync::OnceLock::new();
    if WATCH.get_or_init(||std::env::var("TERM_WATCH").unwrap_or_default())==name {
        use std::io::Write;
        let mut output=std::fs::OpenOptions::new().create(true).append(true)
            .open(std::env::var_os("TERM_OUTPUT").unwrap()).unwrap();
        writeln!(output,"{:?}",value).unwrap();
    }
}
'''

# Observe the result of a consumer, after projection. These observations
# never see the raw binding return, skip marker or perturbation setting.
watched={"term_"+s for s in ("measure_offer","paint_color","host_scroll",
                              "vt_collect","vt_queries","vt_since")}

def consumers(crate):
    def edit(module,old,new):
        file=crate/("src/"+module+".rs")
        src=file.read_text()
        assert src.count(old)==1,(module,old)
        file.write_text(src.replace(old,new))
    edit("measure","Metrics::new(dims[0],dims[1],dims[2])",
         'crate::k::observe("term_measure_offer",dims.map(f32::to_bits)); Metrics::new(dims[0],dims[1],dims[2])')
    edit("paint","fn pick_color(light:",'''fn pick_color(light:u32,dark:u32,is_dark:bool)->Option<Rgb> {
    let rgb=projected_color(light,dark,is_dark);
    crate::k::observe("term_paint_color",rgb);
    rgb
}
fn projected_color(light:''')
    edit("host","ty -= next;",'ty -= next; crate::k::observe("term_host_scroll",self.scroll.get(&p).map(|x|x.to_bits()));')
    edit("vt","self.seen = len;",'self.seen = len; crate::k::observe("term_vt_collect",self.scrolled.len());')
    edit("vt","inline.answered(host, row1);",'inline.answered(host, row1); crate::k::observe("term_vt_queries",row1);')
    edit("vt","String::from_utf8(bytes).unwrap()",'''{
        let text=String::from_utf8(bytes).unwrap();
        crate::k::observe("term_vt_since",text.len());
        text
    }''')

def require_effect(fn,candidates,by_test,work):
    witness=work/"altered.calls"
    marker=work/"changed"
    output=work/"consumer"
    def trial(name,alter):
        exe,directory=by_test[name]
        for file in (witness,marker,output): file.unlink(missing_ok=True)
        child=dict(os.environ,TERM_WITNESS=str(witness),TERM_CHANGED=str(marker),
                   TERM_PERTURB=fn if alter else "",TERM_OUTPUT=str(output),TERM_WATCH=fn)
        p=subprocess.run([exe,"--exact",name],cwd=directory,capture_output=True,
                         text=True,env=child,timeout=240)
        assert witness.exists() and name+"\t"+fn in witness.read_text().splitlines(),(name,fn,p.stderr)
        assert (marker.exists() and marker.read_text()==fn)==alter,(name,fn)
        assert p.returncode==0 or (alter and p.returncode==101 and " ... FAILED" in p.stdout),(name,fn,p.stdout[-500:])
        return p.returncode,output.read_bytes() if output.exists() else b""
    for name in candidates:
        status,effect=trial(name,True)
        if status:
            return dict(test=name,refused_by="rust",exit=status)
        if fn in watched:
            _,base=trial(name,False)
            if effect!=base:
                assert trial(name,False)[1]==base and trial(name,True)[1]==effect,(fn,name)
                return dict(test=name,refused_by="consumer",exit=status)
    raise AssertionError(f"successful K result discarded or unobserved: {fn}")
