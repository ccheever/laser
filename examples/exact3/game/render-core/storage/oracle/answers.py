"""Perturb successful results independently of the pre-call bypass controls."""
import re

def controls(binding):
    source=binding.read_text()
    kinds=dict(re.findall(r'^pub fn (rc_\w+)\(.*?Result<(\w+), LaserError>',source,re.M))
    change={
        'bool':'out_ret=!out_ret;',
        'u32':'out_ret=u32::MAX;',
        'u64':'out_ret=u64::MAX;',
        'i64':'out_ret=-1;',
        'i32':'out_ret=2;',
        'RcDirtyRun':'out_ret.end=u32::MAX;',
        'RcMirror':'out_ret.stride=0; out_ret.bytes=0;',
        'RcPoseRange':'out_ret.len=0;',
        'GDTree':'out_ret.code=12; out_ret.limit=0;',
    }
    per_name={
        'rc_pose_next':'out_ret=0;',
        'rc_mirror_capacity':'out_ret=0;',
        'rc_mirror_get':'out_ret=1;',
        'rc_owner_drain':'out_ret=0;',
        'rc_order_cmp':'out_ret=0;',
        'rc_pose_cover':'out_ret=0;',
        'rc_pose_extent':'out_ret=0;',
        'rc_storage_compare':'out_ret=2;',
        'rc_storage_bind':'out_ret=0;',
        'rc_storage_named':'out_ret=u32::MAX;',
        'rc_sparse_first':'out_ret=0;',
        'rc_pose_read':'out_ret=0xffff_fffe_0000_0000;',
        'rc_owner_bucket':'''static SERIAL:std::sync::atomic::AtomicU32=std::sync::atomic::AtomicU32::new(0);
            out_ret^=SERIAL.fetch_add(1,std::sync::atomic::Ordering::Relaxed);''',
    }
    def insert(m):
        name=m[2]
        wrong=per_name.get(name,change[kinds[name]])
        return m[1]+f'''    if mode==3 {{
        static ONCE:std::sync::Once=std::sync::Once::new();
        ONCE.call_once(||eprintln!("REPLACED {name}"));
        {wrong}
    }}
'''
    source,n=re.subn(r'^(pub fn (rc_\w+)\([^\n]*\n\n(?:    [^\n]*\n)*?    LaserError::from_status\(st\)\?;\n)',insert,source,flags=re.M)
    assert n==len(kinds) and n>0
    binding.write_text(source)
