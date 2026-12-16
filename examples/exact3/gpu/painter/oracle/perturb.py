"""One independent fault per direct adapter site in a test-only build."""
import os, re, subprocess

def change(name,signature):
    # Only alter a successful K result. Keep the Result itself successful:
    # an unwrap() followed by discarding the answer must survive and fail us.
    kind=re.search(r'Result<(\w+),',signature)[1]
    # For projections where the boolean only signals a successful write,
    # corrupt the output itself without changing either success flag.
    if name in ('gp_map_point','gp_matrix','gp_uniform','gp_vertex_layout','gp_default_style'):
        return 'dst.fill(0x7fc00000);'
    if name=='gp_ink':
        return 'if site.file().ends_with("gpu.rs") { out_ret = !out_ret; } else { dst.fill(0x7fc00000); }'
    if name=='gp_blur_samples': return '*count = 0;'
    if name=='gp_box_pass': return 'pixels.fill(0x7fc00000);'
    if name=='gp_sample': return 'color.fill(0x7fc00000);'
    if kind=='bool':
        return 'out_ret = !out_ret;'
    if name in ('gp_save','gp_enqueue','gp_atlas_base','gp_bytes','gp_handle','gp_raster_key','gp_visit','gp_queue'):
        value=kind+'::MAX'
    elif name in ('gp_begin','gp_trim','gp_turn','gp_placed','gp_work','gp_copy_next','gp_append_verb',
                  'gp_route','gp_raster_action','gp_admit','gp_observe','gp_pack_cache','gp_sample_ink'):
        value='99'
    elif name in ('gp_find','gp_create','gp_uploads','gp_refusal','gp_bank_room','gp_copy_cut','gp_plan_tiles',
                  'gp_device_points','gp_path','gp_arc_points','gp_blur','gp_stroke','gp_raster','gp_clip',
                  'gp_decorations','gp_push_clip','gp_restore','gp_destroy','gp_box_path','gp_encode_exgl_v3'):
        value='0'
    elif name=='gp_coverage_run':
        value='u32::MAX'
    elif name=='gp_passes':
        value='999999'
    elif name=='gp_setup':
        value='16'
    elif name=='gp_decode_exgl':
        value='-1'
    elif name=='gp_features':
        return 'out_ret ^= 7;'
    else:
        return 'out_ret ^= 1;'
    return 'out_ret = if out_ret == '+value+' { out_ret ^ 1 } else { '+value+' };'

def instrument(match):
    name=match[1]
    return '#[track_caller]\n'+match[0]+"""
    static SEEN: std::sync::Mutex<std::collections::BTreeSet<(&str,u32,u32)>> =
        std::sync::Mutex::new(std::collections::BTreeSet::new());
    static TARGET: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    let site=std::panic::Location::caller();
    if SEEN.lock().unwrap().insert((site.file(),site.line(),site.column())) {
        let key = format!("""+'"'+name+""" {}:{}:{}",
            std::path::Path::new(site.file()).file_name().unwrap().to_string_lossy(),
            site.line(),site.column());
        println!("called {} by {}",key,std::thread::current().name().unwrap_or("-"));
        if TARGET.get_or_init(|| std::env::var("GP_CHANGE_SITE").ok()).as_ref()==Some(&key) {
            """+change(name,match[0])+"""
            eprintln!("changed {}",key);
        }
    }"""

def verify(work,probe,unit,sites,control):
    owners=dict(re.findall(r'called (gp_\w+ [\w.]+:\d+:\d+) by ([^\s]+)',unit))
    outcomes={}
    for site in sorted(sites):
        # Prefer the API probe. The unit test thread identifies the first
        # stock assertion to try for each site outside the API probe.
        choices=[]
        if site in probe:
            choices.append([work/'adapted_probe'])
        if site in owners:
            choices.append([work/'called_tests','--nocapture','--include-ignored','--exact',owners[site]])
        for cmd in choices:
            try:
                p=subprocess.run(cmd,capture_output=True,text=True,timeout=30,
                    env=dict(os.environ,GP_CHANGE_SITE=site))
            except subprocess.TimeoutExpired:
                continue
            if 'changed '+site not in p.stderr.splitlines(): continue
            if p.returncode==101 and 'panicked at' in p.stderr:
                outcomes[site]='panic'
            elif p.returncode==0 and len(cmd)==1 and control(p.stdout):
                outcomes[site]='mismatch'
            if site in outcomes: break
        if site not in outcomes: print('Unobserved result',site,owners.get(site))
    missing=sites-set(outcomes)
    print('Perturbations',len(outcomes),'of',len(sites),'missing',sorted(missing))
    assert not missing,('Adapter ignored perturbed K answer',missing)
    return dict(entries=len(sites),refused=len(outcomes),outcomes=outcomes)
