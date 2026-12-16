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
    s=replace(s,'    let mut total_lines =','    *out_len = wire.len();',Path(__file__).with_name('flow.rs').read_text())
    s=replace(s,'struct StressParagraph {','struct StressCorpus {','')
    s=s.replace('Vec<StressParagraph>', 'Vec<Prepared>')
    s=replace(s,'            paragraphs.push(StressParagraph {','        }\n    }\n    let prepare_ms','            paragraphs.push(prepared);\n')
    s=replace(s,'    use std::{collections::BTreeMap','    impl DrawFonts {',Path(__file__).with_name('fonts.rs').read_text())
    s=s.replace('!self.0.contains_key(&key)','self.get(key.0,key.1).is_null()')
    s=s.replace('Arc::make_mut(&mut self.0).insert(key, DrawFont(font));','Arc::make_mut(&mut self.0).add(key.0,key.1,font);')
    s=replace(s,'            self.0.get(&(face, size))','        }\n    }\n}', '            self.0.0.lock().unwrap().0.font_get(0,face,size).unwrap() as *const c_void\n')
    return replace(s,'#[cfg(feature = "tier2-stress-lab")]\nfn append_visible_record','#[cfg(feature = "tier2-stress-lab")]\n#[repr(C)]',Path(__file__).with_suffix('.rs').read_text()+'\n')
