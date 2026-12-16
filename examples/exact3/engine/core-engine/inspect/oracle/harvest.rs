use exact_core_engine::{CanonicalCoreOptions, Compiled, CoreEngine, Declaration};
use exact_engine_api::{Answered, Engine, Event, Question, Verdict};
use std::io::Write;

fn log(row: String) {
    let path=std::env::var_os("INSPECT_TRACE").unwrap();
    let mut f=std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
    writeln!(f,"{row}").unwrap();
}

fn sample(engine: &CoreEngine, phase: &str) {
    let name=std::thread::current().name().unwrap().to_owned();
    for flags in [0u32,1,2,4,8,16,32,63] {
        let c=engine.canonical(CanonicalCoreOptions {
            include_raw_epoch_seed: flags&1!=0,
            omit_stamp_relation_seed: flags&2!=0,
            omit_first_slot_seed: flags&4!=0,
            omit_cached_resources_seed: flags&8!=0,
            force_opaque_seed: flags&16!=0,
            quadratic_rescan_seed: flags&32!=0,
        });
        let hex=c.bytes.iter().map(|b|format!("{b:02x}")).collect::<String>();
        log(format!("{name}\t{phase}\t{flags}\t{hex}\t{:?}\t{:?}\t{}\t{}",
            c.opaque,c.boundary_violations,c.work_items,c.work_bytes));
    }
    for (tag,kind,key) in [(0,Declaration::Slot,"count"),(2,Declaration::Action,"inc"),
                            (1,Declaration::Resource,"count"),(0,Declaration::Slot,"open")] {
        if let Some(place)=engine.declared(kind,key) {
            log(format!("decl\t{tag}\t{key}\t{}\t{}\t{}\t{place}",place.file,place.line,place.col));
        }
    }
    if phase=="ran" {
        log(format!("schema\t{name}\t{}",engine.state_schema().unwrap()));
        let t=engine.next_turn_index()-1;
        log(format!("detail\t{name}\t{t}\t{:?}",engine.detail(t)));
    }
}

fn inspect_after(engine:&mut CoreEngine) {
    let path=std::env::var_os("INSPECT_EXTRA").unwrap();
    let mut trace=std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
    let scene=engine.scene();
    let selected=engine.selection_scene();
    assert_eq!(scene,selected.iter().map(|(m,_)|m.clone()).collect::<Vec<_>>());
    let sites:Vec<_>=scene.iter().step_by(2).map(|m|m.site).collect();
    let subset=engine.mounted(&sites);
    assert_eq!(subset,scene.iter().filter(|m|sites.contains(&m.site)).cloned().collect::<Vec<_>>());
    assert!(engine.mounted(&[]).is_empty());
    let plain=engine.plain_mounts();
    let Answered::Texts(files)=engine.sync(Question::Sources).unwrap() else {panic!()};
    let revision=engine.check_contract_revision("wrong","app.contract");
    writeln!(trace,"selection\t{selected:?}").unwrap();
    writeln!(trace,"mounted\t{subset:?}").unwrap();
    writeln!(trace,"plain\t{plain:?}").unwrap();
    writeln!(trace,"sources\t{files:?}").unwrap();
    writeln!(trace,"revision\t{revision:?}").unwrap();
    let next=engine.next_turn_index();
    let latest=engine.detail(next-1).cloned();
    engine.forget_turns(next);
    assert_eq!(engine.detail(next-1),latest.as_ref());
    for i in 0..next-1 {assert!(engine.detail(i).is_none())}
    writeln!(trace,"forgot\t{next}").unwrap();
    let mut matched=0;
    for node in scene.iter().filter_map(|m|m.node) {
        if let Ok(Answered::Site(site))=engine.sync(Question::Site{node}) {
            matched+=1;
            writeln!(trace,"site\t{node}\t{:?}\t{:?}",site.declaration,site.tokens).unwrap();
        }
    }
    assert!(matched>0);
    let mut retired=engine.retire_step();
    while !retired {retired=engine.retire_step()}
    assert!(engine.walk().unwrap().is_none());
    assert_eq!(engine.read_development(|_,_|Ok(())).unwrap_err(),"open a URL before reading development facts");
}
