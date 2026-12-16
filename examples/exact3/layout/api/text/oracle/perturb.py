"""Inject one bad answer after the selected generated wrapper returns from K.

Only dispatch arms the hook. Perturb values, never the status check or
the caller. A discarded answer must produce an unchanged observation.
"""
CHANGES = {
    "call": """match v[0] {
        1 => for j in [0,2,3,4,7] { dst[j]^=1; },
        3 => for j in [0,7,10,11,12] { dst[j]^=1; },
        4 => dst[3]^=1,
        9|17 => dst[0]=0,
        12 => flags[0]^=1,
        13 => dst[4]^=1,
        _ => dst[0]^=1,
    }""",
    "pair": "out_ret=if out_ret==0 {1} else {0};",
    "defaults": "if matches!(op,9|11|12|13) {out_ret=0;} else {out_ret^=1;}",
    "paged_check": "out_ret=!out_ret;",
    "paged_glyph": "out_ret=!out_ret;",
    "page": "out_ret=!out_ret;",
    "rebase": "out_ret=!out_ret;",
    "context": "out_ret=!out_ret;",
    "slice": "out_ret=!out_ret;",
    "fallback": "out_ret=!out_ret;",
    "validate": "out_ret=!out_ret;",
    "order_request": "out_ret=0;",
    "equal": "out_ret=!out_ret;",
    "credit": "if op==2 {out_ret^=1;} else {s[6]^=1;}",
    "owned_finish": "out_ret=u32::MAX;",
    "owned_cache": "out_ret=!out_ret;",
    "shape_window": "dst[3]^=1;",
    "owned_append": "out_ret=0;",
    "owned_load": "out_ret=0;",
    "owned_copy": "out_ret^=1;",
    "owned_resume": "out_ret=false;",
    "owned_hash": "out_ret^=1;",
    "owned_line_op": "out_ret=u32::MAX;",
    "owned_records": "out_ret=0;",
    "owned_offer": "out_ret=false;",
    "owned_poll": "out_ret=0;",
    "wide_request": """match op {
        0 => out_ret=0,
        1 => ranges[1]^=1,
        _ => out_ret^=1,
    }""",
    "hash": """match op {
        0|1 => s[0]^=1,
        2 => s[5]=0,
        3 => s[6]^=1,
        4 => {s[7]^=1;out_ret^=1;},
        _ => out_ret^=1,
    }""",
    "line_value": """match op {
        0 => dst[0]^=1,
        6 => dst[1]^=1,
        _ => out_ret=!out_ret,
    }""",
    "line_op": "out_ret=u32::MAX;",
    "cache": "out_ret=!out_ret;",
}


def change(name, op):
    if name not in CHANGES:
        return ""
    return f'\n    if super::change("{name}",{op}) {{ {CHANGES[name]} super::changed(); }}'


def controls():
    ids="".join(f'"{name}"=>{i},' for i,name in enumerate(CHANGES,1))
    return """
static ARMED: AtomicU32=AtomicU32::new(0);
fn key(name:&str,op:u32)->u32 {
    let id=match name {""" + ids + """_=>panic!("unregistered fault")};
    (id<<8)|op
}
pub fn arm(name:&str,op:u32){ARMED.store(key(name,op),Ordering::Relaxed);}
fn change(name:&str,op:u32)->bool{
    ARMED.compare_exchange(key(name,op),u32::MAX-1,Ordering::Relaxed,Ordering::Relaxed).is_ok()
}
fn changed(){ARMED.store(u32::MAX,Ordering::Relaxed);}
pub fn fired()->bool{ARMED.load(Ordering::Relaxed)==u32::MAX}
"""


def owner_hooks(source, register):
    import re
    # Successful owner calls use a checked pair, a bool match, or u64.
    def hook(m):
        name="owned_"+m[2]
        op="arg_op" if name in ("owned_line_op","owned_finish","owned_cache") else "0"
        counter=register(name)
        return (m[1]+f"        let mut out_ret=({m[3]})?;\n"
                f"        super::super::{counter}.fetch_or(1u32 << ({op}),core::sync::atomic::Ordering::Relaxed);\n"
                f'        if super::super::change("{name}",{op}) {{ {CHANGES[name]} super::super::changed(); }}\n'
                "        Ok(out_ret)\n    }")
    pattern=r"(    pub fn r#(\w+)\(.*?\n(?:        .*\n)*?        status\(.*?\)\?;\n)        (.*)\n    }"
    result,n=re.subn(pattern,hook,source)
    assert n==source.count("    pub fn r#")==11
    return result
