// The harness fills marked regions with the original Rust expressions.
// All answers below are printed by rustc, never by a K source generator.
#![allow(unused,dead_code)]
use std::path::{Path,PathBuf};
type Result<T> = std::result::Result<T,String>;
#[derive(Clone,Copy)]
struct Options { simulator: bool, development: bool, reference: bool }
mod core_product {
    #[derive(Clone, Copy)]
    pub enum Own { Core, Seed, Tier2, DynamicCore }
}
mod origin { pub enum Target<'a> { Standalone(&'a std::path::Path,bool), Resident, Core } }
mod origin_product { #[derive(Clone,Copy)] pub struct Probe<'a>{ pub name: &'a str } }
mod origin_product_tests { pub type LinkEdit<'a> = &'a (); }
// ACTION

fn inspect(index:u32, bits:u32) -> u32 {
    use core_product::Own;
    use BuildAction::*;
    let own=[Own::Core,Own::Seed,Own::Tier2,Own::DynamicCore][(bits&3) as usize];
    let app_dir=Path::new("app");
    let mut selection=String::new();
    let options=Options{simulator:false,development:false,reference: bits&16!=0};
    let resident=(bits&8!=0).then_some(());
    let action=match index {
        0=>Compile, 1=>Link, 2=>LinkWithLaunchAudit(app_dir), 3=>LinkOwn(own),
        4=>LinkObserved(own), 5=>LinkOrigin, 6=>LinkOriginProbe(origin_product::Probe{name:"z"}),
        7=>OriginLinkSeed{origin:bits&4!=0,out:app_dir,edit:&&()},
        8=>LinkImageFieldProbe, 9=>LinkScrollOnlyAutomationSeed,
        10=>RecordSwift{selection:&mut selection,archive:None},
        _=>PrepareAndLink(|_|Ok(PathBuf::new())),
    };
    // INITIAL
    // TARGET
    let tag=match target { origin::Target::Standalone(_,_)=>0, origin::Target::Resident=>1, origin::Target::Core=>2 };
    tag | (compile_only as u32)<<2 | (qualify_origin as u32)<<3 | (unpublished as u32)<<4 | (options.reference as u32)<<5
}

fn fixtures(app:&str,bits:u32) -> u32 {
    let simulator=bits&1!=0;
    let development=bits&2!=0;
    let resident=(bits&4!=0).then_some(());
    let images=true;
    let vectors=true;
    // FIXTURES
    let flags=[appearance_acceptance,accessibility_fixture,notes_checks,captured_input_checks,list_checks,
        navigation_acceptance,scene_admission_acceptance,nested_paging_fixture,dialog_access_fixture,
        nav_pop_acceptance,native_callback_acceptance,
        // OTHER
    ];
    flags.iter().enumerate().fold(0,|m,(i,x)|m|(*x as u32)<<i)
}

mod catalogue {
    pub fn target(simulator:bool) -> &'static str { if simulator {"sim"} else {"device"} }
    pub fn read(_:bool) -> super::Result<std::path::PathBuf>{ Ok("catalogue".into()) }
}
mod swift_hooks {
    pub fn optional_feature_session_archive(target:&str, catalogue:&str, piece:&str, gestures:bool, ibex:bool) -> super::Result<()> {
        assert_eq!((gestures,ibex),(false,true));
        println!("carrier\t{catalogue}/{piece}");
        Ok(())
    }
    pub fn needs_gesture_bridge(plan:&bool) -> bool { *plan }
}
fn prepare_catalogue(sim:bool) -> Result<PathBuf>{
    println!("prebuild\t{}",1+sim as u32);
    Ok(PathBuf::new())
}
mod prebuilt {
    pub fn prepare(stage:impl Fn(&str)->super::Result<()>) -> super::Result<()> {
        println!("prebuild\t3");
        stage("test")
    }
}
// PREBUILD

struct App(bool);
impl App {
    fn join(&self,_:&str) -> &Self { self }
    fn is_file(&self) -> bool { self.0 }
}
fn root() -> PathBuf { "local".into() }
fn archive(bits:u32) -> Result<()> {
    let unpublished=bits&1!=0;
    let own=(bits&2!=0).then_some(());
    let origin=(bits&4!=0).then_some(());
    let resident=(bits&8!=0).then_some(());
    let standalone_drawers=vec![();((bits>>4)&1) as usize];
    let app_dir=App(bits&32!=0);
    let compiled=Some(((bits&64!=0,()),(),()));
    let prepared=(bits&128!=0).then_some(PathBuf::from("ready"));
    let simulator=false;
    // ARCHIVE
    let kind=match archive_root.to_str().unwrap() {
        "local/target/skelios"=>0, "ready"=>3, "catalogue"=>4, _=>unreachable!()
    };
    println!("archive\t{bits}\t{kind}");
    Ok(())
}

fn main() -> Result<()> {
    for bits in 0..32 {
        identity(bits,"auλ","-core","σ","probe");
        identity(bits,"","","","");
    }
    for name in [/* PROBES */] { identity(21,"notebook","","",name); }
    prebuild(false)?;
    prebuild(true)?;
    prebuild_resident()?;
    prebuild_ibex_carrier(true)?;
    for index in 0..12 {
        for bits in 0..32 {
            println!("target\t{index}\t{bits}\t{}",inspect(index,bits));
        }
    }
    for app in std::env::args().skip(1) {
        for bits in 0..8 {
            println!("fixture\t{app}\t{bits}\t{}",fixtures(&app,bits));
        }
    }
    for bits in 0..256 { archive(bits)?; }
    for index in [0,1,7] { for bits in 0..8 { output(index,bits); } }
    Ok(())
}

struct Engine<'a>(&'a str);
impl Engine<'_> { fn suffix(&self) -> &str { self.0 } }
fn identity(bits:u32,app:&str,suffix:&str,session:&str,label:&str) {
    let simulator=bits&1!=0;
    let development=bits&2!=0;
    let origin=(bits&4!=0).then_some(());
    let resident=(bits&8!=0).then_some((session,(),()));
    let probe=(bits&16!=0).then_some(origin_product::Probe{name:label});
    let own=Engine(suffix);
    // LABEL
    // NAME
    // ID
    println!("identity\t{bits}\t{app}\t{suffix}\t{session}\t{label}\t{name}\t{identifier}");
}

fn output(index:u32,bits:u32) {
    let action=match index {
        0=>BuildAction::Compile,
        7=>BuildAction::OriginLinkSeed{origin:true,out:Path::new("seed"),edit:&&()},
        _=>BuildAction::Link,
    };
    let compile_only=matches!(action,BuildAction::Compile);
    let resident=(bits&1!=0).then_some(("",Path::new("resident"),()));
    let simulator=bits&2!=0;
    let reference=bits&4!=0;
    let manifest=();
    let name=String::from("product");
    let mut calls=Vec::new();
    let mut product_directory=|s:&str| { calls.push(s.to_owned()); PathBuf::from(s) };
    // OUTPUT
    // SDK
    let lookup=match calls.first().map(String::as_str) {
        None=>1,
        Some("product")=>0,
        Some("compile-only")=>if out==Path::new("resident") {1} else {2},
        _=>unreachable!(),
    };
    assert!(calls.len()<=1);
    let cache=swift_cache_root==Path::new("compile-only");
    let seed=out==Path::new("seed");
    assert_eq!(out, Path::new(if seed {"seed"} else {["product","resident","compile-only/product"][lookup]}));
    assert!(cache || swift_cache_root==out);
    let value=lookup | (cache as usize)<<2 | (seed as usize)<<3 |
        ((sdk_name=="iphonesimulator") as usize)<<4 | (app_target.is_some() as usize)<<5;
    println!("output\t{index}\t{bits}\t{value}");
}
