mod parser { include!("parser.rs"); }
mod selector { include!("selector.rs"); }
mod fs_ffi { include!("controlled.rs"); }
use fs_ffi::*;
mod owned { include!("owned.rs"); }
include!("packet.rs");

// Nonzero answers or observable writes for every call in the adapter.
// Each iteration short-circuits one binding in this test build only.
fn observes(entry: &str) -> bool {
    let mut dst = [0; 128];
    let mut ids = [0; 3];
    let mut order = [0; 256];
    match entry {
        "cli_fs_leaf" => cli_fs_leaf(b"a/")==Ok(1),
        "cli_fs_path_key" => cli_fs_path_key(b"/",&mut dst)==Ok(1) && dst[0]==1,
        "cli_fs_ir_plan" => cli_fs_ir_plan(false,&[1])==Ok(3),
        "cli_fs_eval" => cli_fs_eval(b"a",b"p.",b"",false,&mut [])==Ok(1),
        "cli_fs_profiled" => cli_fs_profiled(b"color(--",&[1])==Ok(true),
        "cli_fs_refusals" => cli_fs_refusals(b"app.forma",&[9],&mut ids)==Ok(1) && ids[0]==0,
        "cli_fs_counted" => {
            let v=b": 0 tokens, 0 axes (0 tuples): checked\n";
            cli_fs_counted(&packet(0,0,&[]),0,0,0,&mut dst)==Ok(v.len() as i64) && &dst[..v.len()]==v
        },
        "forma_format" => parser::forma_format(b"forma t\n",&mut [0;12],&mut [0;128],&mut [0;128],
            &mut [0;128],&mut dst)==Ok(8) && &dst[..8]==b"forma t\n",
        "forma_lines" => parser::forma_lines(b"forma t",&mut [])==Ok(1),
        "forma_parse" => parser::forma_parse(b"forma t",&mut [0;6],&mut [0;8],&mut [0;48],&mut dst)==Ok(21)
            && dst[20]==b't' && dst[4]==1,
        "cl_anatomy_slot_slot_chains_from_ir" => selector::cl_anatomy_slot_slot_chains_from_ir(
            &[1,0,1],&[7],&mut [0;1],&mut ids)==Ok(4294967297) && ids[0]==7,
        "cl_anatomy_slot_check_slots" => selector::cl_anatomy_slot_check_slots(
            &[],&[],&[7,0],&[7],&mut [0;1],&mut [0;1],&mut dst[..1])==Ok(0) && dst[0]==1,
        "cli_forma_run" => cli_forma_run(&packet(0,0,&["check","x"]),&mut ids)==Ok(11) && ids[0]==1,
        "cli_fs_modes" => cli_fs_modes(b"a=b",&mut ids)==Ok(1) && ids==[0,1,3],
        "cli_forma_design" => cli_forma_design(b"design.forma",false,true)==Ok(2),
        "cli_fs_fold" => cli_fs_fold(false,true,false,false,false)==Ok(5),
        "cli_fs_format" => cli_fs_format(b"x",b"y",true)==Ok(1),
        "cli_forma_admission" => cli_forma_admission(false,true,false)==Ok(true),
        "cli_forma_admission_with_overlay" =>
            cli_forma_admission_with_overlay(&mut [0;4],true,true,&[],0)==Ok(10),
        "cli_forma_svgs" => cli_forma_svgs(b"x",&[0,1,0,1,0,0,0],&mut ids)==Ok(1),
        "cli_forma_serve_run" => cli_forma_serve_run(b"a\n",4,&mut ids,&mut dst)==Ok(1)
            && ids==[1,0,2] && dst[0]==b'a',
        "cli_fs_protocol" => cli_fs_protocol(&mut dst)==Ok(10) && &dst[..10]==b"forma/1.18",
        "cli_fs_route" => cli_fs_route(br#"{"method":"hello"}"#)==Ok(1),
        "cli_digest" => cli_digest(b"",&mut dst)==Ok(64) &&
            &dst[..64]==b"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "cli_fs_stale" => cli_fs_stale(&packet(1,1,&["a","1","a"]),0,true,&mut ids)==Ok(1),
        "cli_fs_issued" => cli_fs_issued(&mut order,0,1,false)==Ok(0) && order[0]==1,
        "cli_forma_known" => cli_forma_known(true,true,false)==Ok(1),
        "cli_forma_known_under" => cli_forma_known_under(true,true,false)==Ok(2),
        "cli_fs_commit" => cli_fs_commit(&mut [1,2,0,0,0,1,0,0],1,2,0,0)==Ok(4),
        "cli_fs_journal" => cli_fs_journal(&packet(0,0,&[]),&mut dst)==Ok(14)
            && &dst[..14]==br#"{"renames":[]}"#,
        "cli_fs_recover" => cli_fs_recover(&[0],&[0],&mut dst)==Ok(4),
        "start"|"writer"|"issue"|"select"|"vacant"|"append"|"read_part"=>{
            let mut h=owned::host::Session::new(2).unwrap();
            h.create(0).unwrap();
            h.create(1).unwrap();
            if entry=="start" { return h.start(0,b"s")==Ok(true); }
            h.start(0,b"s").unwrap();
            match entry {
                "writer"=>h.writer(0,2,b"x",&mut dst)==Ok(1),
                "vacant"=>h.vacant(0)==Ok(1),
                "issue"=>h.issue(0,1,&mut dst)==Ok(7),
                "select"=>{
                    h.issue(0,1,&mut dst).unwrap();
                    h.select(0,b"inv-s-1",false)==Ok(1)
                },
                "append"=>h.append(1,0,0,0,0,b"p")==Ok(true),
                "read_part"=>{
                    h.append(1,0,0,0,0,b"p").unwrap();
                    h.read_part(1,0,&mut [0;5],&mut dst)==Ok(1)
                },
                _=>unreachable!(),
            }
        }
        _=>panic!("no negative control for {entry}"),
    }
}

fn main() {
    let entries=include_str!("bindings.txt");
    for name in entries.lines() {
        if std::env::args().nth(1).is_some_and(|target| target!=name) { continue; }
        assert!(observes(name), "unmodified {name}");
        BYPASS.set(name);
        if observes(name) { eprintln!("substituted {name}"); std::process::exit(19); }
        BYPASS.set("");
        println!("refused {name}");
    }
}
