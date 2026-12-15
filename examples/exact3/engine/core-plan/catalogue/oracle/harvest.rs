#![allow(dead_code, unused_imports)]
extern crate alloc;
use exact_core_plan::{StyleColumn, PROPERTY_WORDS};
use exact_plan::{builder::PlanBuilder, generated::*, Plan, Value};
#[path = "src/catalog.rs"]
mod catalog;
use catalog::AdmissionHost;
#[path = "src/vocab.rs"]
mod vocab;
#[path = "src/support.rs"]
mod support;
#[path = "src/terminal.rs"]
mod terminal;
#[path = "src/rows.rs"]
mod rows;
use support::{Field, Lower};

// Only presence and dispatch are observable by the unmodified rows.rs.
struct Data {
    viewport: Option<()>,
    terminal_surface: Option<()>,
    host_facts: Option<()>,
    accounts: bool,
}
struct Links {
    data: Option<&'static Data>,
    opcodes: fn(&str) -> bool,
}
const NONE: u32=u32::MAX;
fn field(f: Field) -> u32 {
    match f {
        Field::Text=>2, Field::Role=>3, Field::Heading=>4,
        Field::String(s)=>6|((s as u32)<<8),
        Field::Style(p,w)=>5|((p.0 as u32)<<8)|((w as u32)<<24),
        Field::HostStyle(id)=>(id as u32)<<8,
        Field::Column(id,k)=>7|((id as u32)<<8)|((k as u32)<<24),
        _=>panic!(),
    }
}
fn lower(r: Option<Lower>) -> u32 {
    use Lower::*;
    match r {
        None=>NONE,Some(Metadata)=>0,Some(Literal)=>1,Some(ControlType)=>3,
        Some(PlaceholderColour)=>4,Some(Property(f))=>2|(field(f)<<8),
        Some(Paint(i))=>5|((i as u32)<<8),Some(Node(k))=>6|((k as u32)<<8),
        Some(Style(p))=>7|((p.0 as u32)<<8),
        Some(Column(i,k))=>8|((i as u32)<<8)|((k as u32)<<24),
    }
}
fn words() {
    use catalog::*;
    use support::*;
    for (g,group) in [NODES,PROPS,STYLES].into_iter().enumerate() {
        for (i,&(id,_)) in group.iter().enumerate() {
            println!("row\t{}\t{g}\t{i}\t{id}",name(group,id).unwrap());
        }
        for id in (0..=332).chain([u16::MAX]) {
            let at=name(group,id).and_then(|n|group.iter().position(|v|v.1==n));
            println!("name\t\t{g}\t{id}\t{}",at.map_or(NONE,|i|i as u32));
        }
    }
    for (i,&(k,v)) in ROLES.iter().enumerate(){println!("row\t{k}\t3\t{i}\t{v}")}
    for (i,&(id,b,w)) in STATES.iter().enumerate(){println!("row\t{w}\t4\t{i}\t{}",(b<<16)|id as u32)}
    for (g,rs) in [(6,SUPPORT),(7,LIST_SUPPORT)] {
        for (i,&(key,r)) in rs.iter().enumerate() {
            println!("selected\t{key}\t{g}\t{i}\t{}",lower(Some(r)));
        }
    }
    for (i,k) in MUTATION_WORK.iter().enumerate(){println!("row\t{k}\t8\t{i}\t0")}
    for (i,&(key,id,bit)) in UNREAD.iter().enumerate(){
        println!("row\t{key}\t9\t{i}\t{id}");
        for mask in [0,bit,!bit,u32::MAX] {
            println!("unread\t{key}\t{id}\t{i}\t{bit}\t{mask}\t{}\t{}\t{}",
                unread_key::<{u32::MAX}>(mask,key) as u32,
                unread_key::<512>(mask,key) as u32,unread_key::<0>(mask,key) as u32);
        }
    }
    for (i,&(id,f)) in GUARD_CALLS.iter().enumerate(){println!("row\t{f:?}\t10\t{i}\t{id}")}
    for (i,(key,_)) in section_counts(&Plan::default()).iter().enumerate(){println!("row\t{key}\t11\t{i}\t{i}")}
    for (i,key) in [VISIBILITY_KEY,ROOT_FONT_COMMAND,ROOT_FONT_KEY,PAGE_TABLES[0],CATALOGUE].iter().enumerate(){println!("row\t{key}\t15\t{i}\t0")}
    for (i,n) in [KERNEL_DIGEST,HEADING_LEVEL[0] as u64,HEADING_LEVEL[1] as u64,FLAGS[0] as u64,FLAGS[1] as u64,VALUED as u64,RANGE[0] as u64,RANGE[1] as u64,RANGE[2] as u64,VISIBILITY_ID as u64].iter().enumerate(){
        println!("constant\t\t{i}\t{}\t{}",*n as u32,n>>32);
    }
    println!("masks\t\t{PLAIN_TEXT_NONE}\t{UNREAD_ROWS}");
    for id in (0..=333).chain([u16::MAX]){
        println!("id\t\t{id}\t{}\t{}\t{}\t{}\t{}\t{}",
            carried(id).map_or(NONE,|k|k as u32),native_reader_for(id,false),native_reader_for(id,true),
            unread_row(id).unwrap_or(0),unread_style::<PLAIN_TEXT_NONE>(id) as u32,unread_style::<UNREAD_ROWS>(id) as u32);
    }
    let mut keys=std::collections::BTreeSet::<String>::new();
    for (group,prefix) in [(NODES,"node."),(PROPS,"prop."),(STYLES,"style.")] {
        keys.extend(group.iter().map(|r|qualified(prefix,r.1)));
    }
    keys.extend(SUPPORT.iter().chain(LIST_SUPPORT).map(|r|r.0.to_owned()));
    for (group,prefix) in [(Stdlib::ALL.map(|x|x.name()).to_vec(),"stdlib."),(TypeKind::ALL.map(|x|x.name()).to_vec(),"types.kind.")] {
        keys.extend(group.into_iter().map(|s|qualified(prefix,s)));
    }
    keys.extend(Opcode::ALL.map(|op|format!("opcode.{op:?}")));
    keys.extend(include_str!("tests/census.tsv").lines().filter_map(|line|{
        let mut cols=line.split('\t');
        matches!(cols.next()?, "used"|"missing").then(||cols.next().unwrap().to_string())
    }));
    keys.extend(["","stdlib.","types.kind.","types.kind.not","style.rotate","style.rotate_axis","slots.init","command.openURL","command.scrollBy","layout.image-paint-order","layout.positioned-paint-order","value.prop.href","node.unknown-255","prop.unknown-65535","prop.é"].map(String::from));
    let mut rules=vec![];
    for key in keys {
        let r=lookup(&key);
        if let Some(q)=r { rules.push(q); }
        print!("lookup\t{key}\t{}\t{}\t{}",lower(r),lower(terminal::style(&key)),lower(terminal::lookup(&key)));
        for host in [AdmissionHost::Portable,AdmissionHost::UIKit,AdmissionHost::AppKit,AdmissionHost::AndroidCanvas]{
            for u in [false,true] {print!("\t{}",lower(lookup_for(&key,u,host)));}
        }
        println!();
    }
    use exact_core::scene_delta::columns::Kind;
    rules.extend([Kind::Str,Kind::Bool,Kind::Int,Kind::Float].map(|k|Lower::Column(65535,k)));
    rules.sort_by_key(|r|lower(Some(*r)));
    rules.dedup_by_key(|r|lower(Some(*r)));
    for r in rules {
        println!("lower\t\t{}\t{}\t{}\t{}\t{}",lower(Some(r)),r.style().map_or(NONE,|p|p.0 as u32),r.column() as u32,
            r.field(false).map_or(NONE,field),r.field(true).map_or(NONE,field));
        if let Some(f)=r.field(false) {
            println!("named\t{}\t{}",named(f).unwrap_or(""),field(f));
        }
    }
}

fn numeric() {
    use StyleColumn::*;
    for c in [Web,Ios,Mac,Neutral,Material,Terminal] {
        println!("inset\t\t{}\t{}", c as u32,exact_core_plan::vocab::list_row_inset(c).map_or(NONE,f32::to_bits));
    }
    let mut bits=vec![0,1,0x000fffffffffffff,0x0010000000000000,0x7fefffffffffffff,0x7ff0000000000000,0x7ff8000000000034];
    for v in [0.5_f64,1.,1.5,2.5,6.,4503599627370496.,9007199254740992.] {
        bits.extend([v.to_bits()-1,v.to_bits(),v.to_bits()+1]);
    }
    let mut seed=0x789abc0123u64;
    for _ in 0..128 {
        seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        bits.push(seed);
    }
    for b in bits {
        for raw in [b,b^(1<<63)] {
            let x=f64::from_bits(raw);
            let r=vocab::f64_round(x).to_bits();
            let c=vocab::f64_ceil(x).to_bits();
            println!("float\t\t{}\t{}\t{}\t{}\t{}\t{}\t{}",raw as u32,raw>>32,exact_core_plan::vocab::f64_fract_is_zero(x) as u32,r as u32,r>>32,c as u32,c>>32);
        }
    }
}

fn main() {
    use catalog::AdmissionHost::*;
    use StyleColumn::*;
    for host in [Portable, UIKit, AppKit, AndroidCanvas] {
        for column in [Some(Web), Some(Ios), Some(Mac), Some(Neutral), Some(Material), Some(Terminal), None] {
            println!("viewport\t\t{}\t{}\t{}", host as u32, column.map_or(u32::MAX, |c| c as u32),
                     host.uikit_viewport(column) as u32);
        }
    }
    words();
    numeric();
}
