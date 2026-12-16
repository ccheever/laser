// The four modules are extracted verbatim by the lead's calls_fixture.py.
// The K path receives compiled list definitions, never a Rust registration
// or shape for the selected game.
#![allow(dead_code, unused_imports)]
use exact_game_core::{Data, Game, List, Registration};

#[cfg(schema_closed)]
mod gc {
    include!(env!("SCHEMA_ABI"));
}

#[cfg(schema_closed)]
fn bind(tag: u32, name: &str, game: Option<&'static List>) -> Option<(Registration, Vec<u8>)> {
    let core = Registration::new().lists()[0];
    let mut defs = vec![core];
    if let Some(list) = game {
        defs.insert(0, list);
    }
    let catalog: Vec<u64> = defs
        .iter()
        .flat_map(|l| {
            [
                l.id.0,
                l.columns.len() as u64,
                l.looks.len() as u64,
                l.resources.len() as u64,
            ]
        })
        .collect();
    let mut shape = vec![0; 18];
    if std::env::var_os("SKIP_BIND").is_some() {
        return None;
    }
    let mut plan = gc::gc_schema_game(tag, name.as_bytes(), &catalog, &mut shape).unwrap();
    if std::env::var_os("ALTER_BIND").is_some() {
        plan.hz ^= 1;
    }
    if plan.count == 0 {
        return None;
    }
    assert!(std::ptr::eq(defs[plan.first as usize], core));
    let mut r = Registration::new()
        .hz(plan.hz)
        .page_rows(plan.page_rows as usize);
    if plan.count == 2 {
        r = r.list(defs[plan.second as usize]);
    }
    shape.truncate(plan.written as usize);
    Some((r, shape))
}

fn observe<G: Game>(tag: u32, name: &str, list: Option<&'static List>) {
    #[cfg(schema_closed)]
    let Some((r, shape)) = bind(tag, name, list) else {
        println!("refused {tag}");
        return;
    };
    #[cfg(schema_closed)]
    let (r, shape) = if std::env::var_os("DISCARD_BIND").is_some() {
        let mut writer = exact_game_core::data::Writer::new();
        G::Args::shape().encode(&mut writer);
        (G::registration(), writer.as_bytes().to_vec())
    } else {
        (r, shape)
    };
    #[cfg(not(schema_closed))]
    let (r, shape) = {
        let _ = (name, list);
        let mut writer = exact_game_core::data::Writer::new();
        G::Args::shape().encode(&mut writer);
        (G::registration(), writer.as_bytes().to_vec())
    };
    println!("game {tag} {} {shape:?}", r.tick_rate());
    for l in r.lists() {
        println!("list {} {}", l.id.0, l.name);
        for c in l.columns {
            println!("column {} {} {:?}", c.id, c.name, c.reads);
        }
        for item in l.resources {
            println!("resource {} {}", item.id, item.name);
        }
        for item in l.looks {
            println!("look {} {}", item.id, item.name);
        }
    }
}

mod scene {
    include!("scene.rs");
    pub fn check() {
        super::observe::<Scene>(0, "", None);
    }
}
mod field {
    include!("field.rs");
    pub fn check() {
        super::observe::<Field>(
            1,
            concat!(env!("CARGO_PKG_NAME"), "::", module_path!()),
            Some(list()),
        );
    }
}
mod ordinary {
    include!("ordinary.rs");
    pub fn check() {
        super::observe::<Ordinary>(
            2,
            concat!(env!("CARGO_PKG_NAME"), "::", module_path!()),
            Some(list()),
        );
    }
}
mod scratch {
    include!("scratch.rs");
    pub fn check() {
        super::observe::<Example>(
            3,
            concat!(env!("CARGO_PKG_NAME"), "::", module_path!()),
            Some(list()),
        );
    }
}
fn main() {
    scene::check();
    field::check();
    ordinary::check();
    scratch::check();
}
