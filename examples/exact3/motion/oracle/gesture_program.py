from pathlib import Path
import re


def probe(root,cargo):
    path=root/"src/gesture/program.rs"
    src=path.read_text()
    recorder=Path("oracle/gesture_program.rs").read_text()
    wrappers=[]
    # Interpose on calls in the original module. Keep each private body intact.
    names=["rubber_band","rubber_band_inv","scale_rubber_band","scale_rubber_band_inv","eval","swipe","default_swipe","sheet_detents","height_drag","photo_transform","validate","eval_scalar_bounds","mask_and_clamp_velocity","select_detent"]
    for i,name in enumerate(names):
        pat=r"pub(?:\(crate\))? fn "+name+r"\((.*?)\) -> ([^{]+)\{"
        m=re.search(pat,src,re.S)
        header=m.group(0)
        src=src.replace(header,header.replace("fn "+name,"fn traced_"+name),1)
        args=[p.strip().split(":")[0] for p in m[1].split(",") if p.strip()]
        call=("self." if args[0] in ["self","&self"] else "Self::" if 5<=i<=9 else "")+"traced_"+name
        call+="("+",".join(a for a in args if "self" not in a)+")"
        prefix=""
        if i<4: save="measure("+str(i)+",&["+",".join(args)+",answer],&[]);"
        elif i==4: save="measure(4,&[&map_row(self)[..],&[x,answer]].concat(),&[]);"
        elif i<=9:
            inputs=["direction as u32 as f64,knee,resistance,committed_target.is_some() as u8 as f64,committed_target.unwrap_or_default()","direction as u32 as f64","property as u32 as f64,resistance","min_height,max_height","center[0],center[1],min_scale,max_scale"][i-5]
            save=f"capture({i},&[{inputs}],&answer,&[]);"
        elif i==10: save='capture(10,&[],self,match &answer{Ok(())=>&[],Err(GestureError::InvalidSpec(s))=>s.as_bytes(),_=>panic!()});'
        elif i==11:
            prefix="let saved=[*dyn_clamp_min,*dyn_clamp_max];"
            save="measure(11,&[&[caught,origin,delta,property as u32 as f64][..],&bound_row(bounds),&saved,&[answer,*dyn_clamp_min,*dyn_clamp_max]].concat(),&[]);"
        elif i==12: save="measure(12,&[property as u32 as f64,channel as u32 as f64,v.x,v.y,answer.x,answer.y,answer.z,answer.w],&[]);"
        else: save="measure(13,&[&[current,velocity,tau_s,answer][..],detents].concat(),&[]);"
        body='/// Observe calls by the stock tests.\n'+header+prefix+"let answer="+call+";"+save+"answer}"
        if i==4: body="impl RangeMap {"+body+"}"
        if 5<=i<=10: body="impl GestureProgram {"+body+"}"
        wrappers.append(body)
    path.write_text(src+'\ninclude!("../../program_probe.rs");\n')
    cases=(root/"tests/it/gesture/program.rs").read_text().replace("exact_motion::","crate::")
    helper=(root/"tests/it/gesture/mod.rs").read_text().split("fn assert_exact_once")[0].replace("exact_motion::","crate::")
    recorder=recorder.replace("// ROWS",Path("oracle/program_rows.rs").read_text())
    recorder=recorder.replace("// CASES","mod inputs {\n"+helper+"mod original {\n"+cases+"\n}}")
    (root/"program_probe.rs").write_text(recorder+"\n"+"\n".join(wrappers))
    log=cargo("gesture_program","test","--lib","-p","exact-motion","program_probe::","--","--nocapture","--test-threads=1")
    rows=re.findall(r"PROGRAM ([a-f0-9]+)",log)
    assert str(recorder.count("#[test]"))+" passed; 0 failed" in log and len(rows)>1000,(len(rows),log[-360:])
    return "\n".join(rows)+"\n"
