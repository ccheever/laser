"""Faults in the disposable test bindings, after the real K call succeeds."""
import re

# Mutate the part of the answer consumed by this operation. For unbook
# the API is void and the observable answer is the edited reservation.
EDITS = {
    'ad_advance_refresh': 'out_ret = 1;',
    'ad_begin': 'out_ret = if out_ret == 0 { 2 } else { 0 };',
    'ad_answer': 'out_ret = if out_ret == 1 { 3 } else { 1 };',
    'ad_filled': 'out_ret = if out_ret == 4 { 5 } else { 4 };',
    'ad_kept_path': 'out_ret = 0;',
    'ad_reply': 'out_ret = if out_ret == 1 { 2 } else { 1 };',
    'ad_land': 'out_ret = if out_ret == 2 { 0 } else { 2 };',
    'ad_refused': 'out_ret = if out_ret == 1 { 0 } else { 1 };',
    'ad_begin_hold': 'out_ret.stamp.revision ^= 1;',
    'ad_stamp': 'out_ret.opened ^= 1;',
    'ad_visit_hold': 'out_ret = if out_ret == 1 { 0 } else { 1 };',
    'ad_refresh_ticket': 'out_ret.attempt ^= 1;',
    'ad_sign_ticket': 'out_ret.attempt ^= 1;',
    'ad_unbook': 'slot.active = !slot.active;',
    'ad_growth': 'out_ret = -1;',
    'ad_find_source': 'out_ret = 0;',
    'ad_issue': 'out_ret = 0;',
    'ad_cancel': 'out_ret ^= 4;',
    'ad_spend': 'out_ret ^= 4;',
}
BY_TYPE = {
    'bool': 'out_ret = !out_ret;',
    'u32': 'out_ret ^= 0x80000000;',
    'i32': 'out_ret ^= i32::MIN;',
    'u64': 'out_ret ^= 1 << 63;',
}


# Ignore non-actionable polling visits. Only replace a result once
# it makes a decision visible to the application.
WHEN = {
    'ad_advance_refresh': 'out_ret == 2',
    'ad_drain': 'out_ret',
    'ad_partition': 'out_ret',
    'ad_follow': 'out_ret',
    'ad_unpark': 'out_ret == 1',
}


def insert(src):
    entries=set()
    def inject(m):
        name, result=m.groups()
        change=EDITS.get(name) or BY_TYPE[result]
        assert name not in entries
        entries.add(name)
        return m[0]+'''
    static CHANGED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if std::env::var("AD_ANSWER").as_deref() == Ok("NAME")
        && std::env::var("AD_THREAD").map_or(true, |v| std::thread::current().name() == Some(v.as_str()))
        && (WHEN)
        && !CHANGED.swap(true, std::sync::atomic::Ordering::Relaxed) {
        EDIT
        eprintln!("AD_CHANGED NAME");
    }'''.replace('WHEN',WHEN.get(name,'true')).replace('EDIT',change).replace('NAME',name)
    src=re.sub(r'^pub fn (ad_\w+)\([^\n]*\) -> Result<(\w+), LaserError> \{\n(?:    [^\n]*\n)*?    LaserError::from_status\(st\)\?;',inject,src,flags=re.M)
    assert entries==set(re.findall(r'^pub fn (ad_\w+)\(',src,flags=re.M))
    assert set(EDITS)<=entries
    return src
