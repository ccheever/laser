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
