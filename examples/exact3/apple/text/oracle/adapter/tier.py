from pathlib import Path

def replace(s,a,b,value):
    start=s.index(a)
    return s[:start]+value+s[s.index(b,start):]

def install(s):
    s=replace(s,'/// Realistic multilingual corpus','#[cfg(feature = "tier2-stress-lab")]\nconst STRESS_FONT_SIZE','')
    s=s.replace("""SAMPLES
        .iter()
        .map(|&(dir, text)| (Items::plain(text), dir))
        .collect()""","stress_samples()")
    s=s.replace('f.weight_max.max(f.weight)','crate::tier_k::apple_text_weight(f.weight.into(), f.weight_max.into()).unwrap() as _')
    s=s.replace('let n = bytes.len().min(cap);','let n = crate::tier_k::apple_tier2_benchmark_into(bytes.len() as u64,cap as u64,true).unwrap() as usize;')
    s=s.replace('let rounds = if count >= 500 { 2 } else { 3 };','let rounds = crate::tier_k::apple_session_tier2_benchmark(count as u32).unwrap();')
    s=replace(s,'    const SWEEP:', '    let paragraphs: Vec<(Items, Direction)>', '    let sweep: [f64;8]=core::array::from_fn(|i| f64::from(crate::tier_k::apple_text_sweep(i as u32).unwrap()));\n')
    s=s.replace("SWEEP","sweep")
    s=s.replace('state.env_revision.get().wrapping_add(1)','crate::tier_k::apple_session_tier2_invalidate_env(state.env_revision.get()).unwrap()')
    s=s.replace('width.clamp(80.0, 2000.0)','f32::from_bits(crate::tier_k::apple_text_reflow_width(width.to_bits()).unwrap())')
    s=replace(s,'    let vis_top =','    let mut wire','')
    s=replace(s,'    let mut total_lines =','    let mut line_buf','    let mut progress=[0u32;5];\n')
    s=replace(s,'                let h = line_buf','            }\n        } else {','''                let (block,height)=line_buf.last().map_or((0,0), |l|(l.block.raw(),l.height.raw()));
                p.lines=line_buf.len() as u32;
                assert!(crate::tier_k::apple_text_place(&mut progress,block,height,p.lines).unwrap());
                p.y=f32::from_bits(progress[3]);
                p.height=f32::from_bits(progress[4]);
                if crate::tier_k::apple_text_intersects(progress[3],progress[4],scroll_y.to_bits(),viewport_h.to_bits()).unwrap() {
                    append_visible_record(&mut wire,idx as u32,p.y,p.height,&line_buf);
                    progress[2]+=1;
                }
''')
    s=replace(s,'                let h = metrics.height','            }\n            // Pass 2','''                p.lines=metrics.line_count as u32;
                assert!(crate::tier_k::apple_text_place(&mut progress,0,metrics.height.raw(),p.lines).unwrap());
                p.y=f32::from_bits(progress[3]);
                p.height=f32::from_bits(progress[4]);
''')
    s=s.replace('visible_count += 1;', 'progress[2]+=1;')
    s=replace(s,'    let total_height =','    *out_len = wire.len();','''    assert!(crate::tier_k::apple_session_stress_reflow(&progress,corpus.paragraphs.len() as u32,reflow_ns,&mut wire).unwrap());
''')
    return replace(s,'#[cfg(feature = "tier2-stress-lab")]\nfn append_visible_record','#[cfg(feature = "tier2-stress-lab")]\n#[repr(C)]',Path(__file__).with_suffix('.rs').read_text()+'\n')
