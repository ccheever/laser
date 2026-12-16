use super::*;
use serde_json::json;

fn plan(bits: u32, catalogue: &str, piece: &str) -> CoreArchivePlan {
    let bit = |n: u32| bits & (1u32 << n) != 0;
    let mut p = Selected::of(&BuildAction::LinkOwn(Own::Core))
        .ios_plan(bit(0), (catalogue, "aarch64-apple-ios", piece), bit(10));
    p.images = bit(1);
    p.worlds = bit(2);
    p.tier2 = bit(3);
    p.gestures = bit(4);
    p.tier2_stress_lab = bit(5);
    p.literal_colours = bit(6);
    p.debug_info = bit(7);
    p.appkit_host = bit(8);
    p.mac_reader = bit(9);
    p.ibex_carrier = bit(11);
    p.app_modules = bit(12);
    p.app_module_views = bit(13);
    p.worker_haptics = bit(14);
    p.clipboard_writer = bit(15);
    p.bar_menus = bit(16);
    p.date_picker = bit(17);
    p.select_control = bit(18);
    p.mac_store = bit(19).then(PathBuf::new);
    p
}

#[test]
fn core_harvest() {
    let mut rows = vec![];
    for (c, p) in [("rust", "session"), ("rust", "shown"), ("rust-native", "inputs"),
                   ("rust-typography", "session"), ("rusty", "session"), ("rust", "session2")] {
        for bits in std::iter::once(0).chain((0..20).map(|i| 1 << i)) {
            rows.push(json!(["minimal",bits,c,p,plan(bits,c,p).uses_no_std()]));
        }
    }
    let catalogues = ["rust","rust-typography","rust-native","rust-admission","rust-vectors",
        "rust-vectors-typography","rust-vectors-native","rust-vectors-admission"];
    let pieces = ["session","transport","shown","inputs"];
    for base in catalogues {
        for suffix in ["", "-images"] {
            let c = format!("{base}{suffix}");
            for d in [false,true] {
                for p in pieces {
                    let (a,b)=admit(d,&c,p).unwrap();
                    rows.push(json!(["admit",d,c,p,a,b]));
                }
            }
        }
    }
    for (c,p) in [("rust-vectors","vectors"),("rust","images"),("rust","images_shown"),
        ("rust-unknown","session"),("rust-images-images","inputs"),("",""),("-images","shown"),
        ("rust","Session"),("rust-","session"),("rust","session ")] {
        let Failure::Findings(f)=admit(false,c,p).unwrap_err() else {panic!()};
        rows.push(json!(["refuse",c,p,f[0].message]));
    }
    let mut recipe_case = |dir:&str,c:&str,p:&str,b:u32,l:Option<&str>| {
        let a=plan(b,c,p);
        let args=core_archive_recipe(dir,&a,l).unwrap();
        rows.push(json!(["recipe",dir,a.target,c,p,b,l,args]));
    };
    for (c,p,b) in [
        ("rust","session",0),("rust","session",1024),("rust","shown",0),
        ("rust-native","inputs",2),("rust-typography","shown",8),
        ("rust-typography","session",40),("rust-typography","shown",40),
        ("rust-vectors-native","session",8),("rust-vectors-admission-images","shown",10),
        ("rust-native","inputs",20),("rust-native","session",28),
        ("rust-native","session",1024),("rust-native","session",66560),
        ("rust-native","session",132096),("rust-native","session",263168),
    ] { recipe_case("out",c,p,b,Some("links.rs")); }
    for l in [None,Some("links.rs")] {
        recipe_case("target/skelios/device-hello-core-release/rust-core","rust","session",0,l);
    }
    for b in (0..20).map(|n|1<<n).chain([0,0xfffff,0x7ffff,0x80100,0x81100]) {
        recipe_case("","rust","inputs",b,None);
        recipe_case("out","rust","session",b,Some(""));
    }
    let mut seed=0x83cc6651u32;
    for i in 0..64 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let c=format!("{}{}",catalogues[i%8],if i&8==0 {""} else {"-images"});
        let l=[Some("a b/β.rs"),Some("\"\\\t\n\r\0\u{7f}\u{1}\u{301}\u{200d}"),None,Some("🙂")][i%4];
        recipe_case("build /x",&c,pieces[(i/16)%4],seed&0xfffff,l);
    }
    for c in ["rust-typography","rust-vectors-admission-images","rust-native","rust"] {
        for extra in [vec![],vec!["exact_no_scene_colours"],vec!["exact_no_scene_colours","exact_host_appkit"],vec!["exact_host_appkit","x","x"]] {
            let args=dynamic_recipe("out","aarch64-apple-ios",c,"inputs",&extra);
            rows.push(json!(["dynamic","out","aarch64-apple-ios",c,"inputs",extra,args]));
        }
    }
    fs::write(std::env::var("CORE_OUTPUT").unwrap(), serde_json::to_vec_pretty(&rows).unwrap()).unwrap();
}
