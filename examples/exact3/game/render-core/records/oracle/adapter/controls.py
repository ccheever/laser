"""Trace each generated binding before and after successful native calls."""
import re

# A wrong successful reply catches adapters that invoke K and then
# substitute a locally computed answer. Keep every fault independent.
answers = {
    'gd_tree':'out_ret.used=u32::MAX',
    'rc_user_change':'out_ret.code=99',
    'rc_user_step':'out_ret.count=0',
    'rc_user_get':'out_ret=u32::MAX',
    'rc_clip_id_slot':'out_ret=0',
    'rc_clip_alloc':'out_ret=0',
    'rc_records_alloc_clip':'out_ret.slot=0',
    'rc_clip_refs':'out_ret=0',
    'rc_clip_arithmetic':'out_ret=2',
    'rc_scissor':'out_ret.width=0',
    'rc_clip_split':'out_ret.invalid=1',
    'rc_count_index':'out_ret.code=99',
    'rc_count_next':'out_ret.found=false',
    'rc_count_vertices':'out_ret=1u64<<32',
    'rc_count_layout':'out_ret=1',
    'rc_count_range':'out_ret=601',
    'rc_count_select':'out_ret=1u64<<32',
    'rc_count_policy':'out_ret=244',
    'rc_count_step':'out_ret.actions=8',
    'rc_count_push':'out_ret.count=0',
    'rc_break_search':'out_ret^=1',
    'rc_payload_vacant':'out_ret.generation=u32::MAX',
    'rc_payload_extent':'out_ret=0',
    'rc_payload_issue':'out_ret=out_ret.wrapping_add(1)',
    'rc_next_generation':'out_ret=1u64<<32',
    'rc_record_set':'out_ret=2',
    'rc_record_order':'out_ret=0',
    'rc_store_set':'out_ret.pose=u32::MAX',
    'rc_store_queue':'out_ret=0',
    'rc_store_reorder':'out_ret=0',
    'rc_store_sort':'out_ret=221',
    'rc_store_revision':'out_ret=0',
    'rc_store_remove':'out_ret=3',
    'rc_store_find':'out_ret=0',
    'rc_seam_dispatch':'out_ret=7',
    'rc_seam_member':'out_ret=1u64<<32',
    'rc_seam_edges':'out_ret=0',
    'rc_key_search':'out_ret.code=4',
    'rc_key_span':'out_ret.end=u32::MAX',
}

def install(work,binding):
    def inject(m):
        name,ty=m[2],m[3]
        if name not in entries: return m[0]
        reply='out_ret=!out_ret' if ty=='bool' else answers[name]
        return m[1]+f'''
    static MODE:std::sync::OnceLock<String>=std::sync::OnceLock::new();
    let mode=MODE.get_or_init(||std::env::var("RC_CHECK_CALL").unwrap_or_default());
    if mode=="{name}" {{
        eprintln!("BYPASSED {name}");
        return Err(LaserError::Fail(0x5243));
    }}
'''+m[4]+f'''
    if mode=="replace_{name}" {{
        eprintln!("REPLACED {name}");
        {reply};
    }}
    if mode=="trace" {{
        std::thread_local!(static SEEN:std::cell::Cell<bool>=const{{std::cell::Cell::new(false)}});
        if !SEEN.replace(true){{eprintln!("ENTERED {name}");}}
    }}
'''
    body=re.sub(r'^(pub fn (\w+)\([^\n]*\) -> Result<(\w+), LaserError> \{\n)((?:    [^\n]*\n)*?    LaserError::from_status\(st\)\?;\n)',inject,binding.read_text(),flags=re.M)
    assert set(re.findall(r'ENTERED (\w+)',body))==entries
    out=work/'witness.rs'
    out.write_text(body)
    return out

def actual(tree):
    src=tree/'game/render-core/src'
    files=['records.rs','clip.rs','counted.rs','records/seams.rs']
    text='\n'.join((src/file).read_text() for file in files)
    text+='\n'.join(line for line in (src/'renderer/sync.rs').read_text().splitlines() if 'rc_break_search(' in line)
    return set(re.findall(r'(?:k|crate::rc_native)::((?:rc_|gd_)\w+)\(',text))
