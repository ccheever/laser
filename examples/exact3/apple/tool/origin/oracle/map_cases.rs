
fn sample_rule(rule:u32,map:&[u8],selected:bool,opener:&str,answer:Result<()>)->Result<()>{
    let names=ledger::live_symbols(map)?.iter().map(|v|std::str::from_utf8(v).unwrap()).collect::<Vec<_>>().join("\n");
    observe(serde_json::json!(["map_rule",[rule,names,selected,opener],answer.is_ok()]));
    answer
}
fn check_requests(app:&str,map:&[u8],selected:bool)->Result<()>{
    sample_rule(0,map,selected,"",super::check_requests(app,map,selected))
}
fn check_projected(app:&str,map:&[u8],selected:bool)->Result<()>{
    sample_rule(1,map,selected,"",super::check_projected(app,map,selected))
}
fn check_write_stamps(app:&str,map:&[u8],selected:bool)->Result<()>{
    sample_rule(2,map,selected,"",super::check_write_stamps(app,map,selected))
}
fn check_origin_clock(map:&[u8],open:&str,wake:bool)->Result<()>{
    sample_rule(3,map,wake,open,super::check_origin_clock(map,open,wake))
}
fn check_map(app:&str,map:&[u8],envelope:Option<&[u8]>)->Result<()>{
    let answer=super::check_map(app,map,envelope);
    if super::check_projected(app,map,false).is_err(){
        return sample_rule(1,map,false,"",answer)
    }
    sample_rule(4,map,false,"",answer)
}
fn same_bundle_bytes(actual:u64,expected:u64)->Result<()>{
    let answer=super::same_bundle_bytes(actual,expected);
    observe(serde_json::json!(["bundle_equal",[actual,expected],answer.is_ok()]));
    answer
}
#[test]
fn complete_clock_tables() {
    for open in ["exact_origin_view_open","exact_origin_view_open_wall","exact_origin_view_open_monotonic","exact_origin_view_open_clocked"] {
        let mut map=format!("# Symbols:\n# Address\tSize\tFile  Name\n0x1000\t0x10\t[  1] _{open}\n0x1010\t0x10\t[  1] _main\n").into_bytes();
        check_origin_clock(&map,open,false).unwrap();
        for entry in WAKE {
            map.extend_from_slice(b"0x1020\t0x10\t[  1] ");
            map.extend_from_slice(entry);
            map.push(b'\n');
        }
        check_origin_clock(&map,open,true).unwrap();
        assert!(check_origin_clock(&map,open,false).is_err());
        map.extend_from_slice(b"0x1030\t0x10\t[  1] _exact_origin_view_open_other\n");
        assert!(check_origin_clock(&map,open,true).is_err());
    }
}
