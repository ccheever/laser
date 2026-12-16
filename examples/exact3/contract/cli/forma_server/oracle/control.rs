mod fs_ffi { include!("controlled.rs"); }
use fs_ffi::*;
include!("packet.rs");

// Nonzero answers or observable writes for every call in the adapter.
// Each iteration short-circuits one binding in this test build only.
fn observes(entry: &str) -> bool {
    let mut dst = [0; 128];
    let mut ids = [0; 3];
    let mut order = [0; 256];
    match entry {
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
        _=>panic!("no negative control for {entry}"),
    }
}

fn main() {
    let entries=include_str!("bindings.txt");
    for name in entries.lines() {
        assert!(observes(name), "unmodified {name}");
        BYPASS.set(name);
        assert!(!observes(name), "bypass survived for {name}");
        BYPASS.set("");
        println!("refused {name}");
    }
}
