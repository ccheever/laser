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
    "defaults": "if matches!(op,9|11|12|13) {out_ret=0;} else {out_ret^=1;}",
    "append": "store[3]^=1;",
    "from": "store[0]^=1;",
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
    "records": "out_ret=!out_ret;",
    "cache": "out_ret=!out_ret;",
    "offer": "out_ret=false;",
    "poll": "out_ret=0;",
}


def change(name, op):
    if name not in CHANGES:
        return ""
    # Wait until the grow-and-retry path actually installed the block.
    guard = "out_ret && " if name == "offer" else ""
    return f'\n    if {guard}super::change("{name}",{op}) {{ {CHANGES[name]} }}'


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
    ARMED.compare_exchange(key(name,op),u32::MAX,Ordering::Relaxed,Ordering::Relaxed).is_ok()
}
pub fn fired()->bool{ARMED.load(Ordering::Relaxed)==u32::MAX}
"""
