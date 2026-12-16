use std::{collections::{BTreeSet,BTreeMap},cell::{RefCell,Cell}};
type Value=exact_plan::Value;
#[derive(Default)]
struct Site {region:u32}
#[derive(Default)]
struct Context {prop:Option<Value>,changed:bool}
impl Context {
    fn component_prop(&self,_:u32)->Option<&Value>{self.prop.as_ref()}
    fn same_component_props(&self,_:&Self,_:impl Fn(&Value,&Value)->bool)->bool{!self.changed}
}
mod rows {use super::*; include!("identical.rs");}
struct Frame {index:u32,value:Option<Value>}
#[derive(Default)]
struct SoleSite {context:Context,frames:Vec<Frame>,literal:bool}
struct Plan {component_defs:Vec<u32>}
impl SoleSite {fn literal_argument(&self,_:&Plan,_:u32)->bool {self.literal}}
include!("changes.rs");

pub fn cases(){
    let plan=Plan{component_defs:vec![0]};
    for bits in 0..16 {
        for arg in 0..4 {
            let mut old=List::default();
            let mut site=SoleSite::default();
            old.site.frames.push(Frame{index:0,value:None});
            site.frames.push(Frame{index:bits&1,value:None});
            old.subject_enclosing=bits&2!=0;
            old.row_enclosing.set(bits&4!=0);
            old.site.context.changed=bits&8!=0;
            old.subject_props.insert(0);
            old.site.literal=arg==3;
            if arg<2 {
                old.site.context.prop=Some(Value::Number(0.));
                site.context.prop=Some(Value::Number(arg as f64));
            }
            let change=old.enclosing_change(&plan,&site);
            super::emit(10,&[bits as u64,arg],&[change.refreshes_rows() as u64,change as u64]);
        }
    }
    for n in 0..=3 {
        for mask in 0..1u64<<n {
            for off in 0..=1 {
                let mut old=List::default();
                let mut next=List::default();
                for i in 0..n {
                    let reads=if mask&(1<<i)!=0 {BTreeSet::from([7])} else {BTreeSet::from([8])};
                    old.measured_reads.rows.0.insert(i as u64,reads.clone());
                    old.mounted.push(Mounted{child:Child::Row(i),reads});
                    old.items.push(Row{identity:i.to_string()});
                }
                old.measured_reads.cells.0.insert(7,mask.count_ones() as usize+off);
                let mut index=SizeIndex::default();
                next.invalidate_for_changes(&old,&mut index,&BTreeSet::from([7])).unwrap();
                let mut expected=vec![index.invalidated.len() as u64];
                expected.extend(index.invalidated);
                super::emit(11,&[n as u64,mask,off as u64],&expected);
            }
        }
    }
}
#[derive(Default)]
struct List {
    site:SoleSite,subject_enclosing:bool,row_enclosing:Cell<bool>,subject_props:BTreeSet<u32>,
    mounted:Vec<Mounted>,measured_reads:Reads,items:Vec<Row>,zeroes:RefCell<BTreeSet<String>>
}
#[derive(Default)]
struct Directory<T>(BTreeMap<u64,T>);
impl<T> Directory<T> {fn get(&self,k:u64)->Option<&T>{self.0.get(&k)}}
#[derive(Default)]
struct Reads{cells:Directory<usize>,rows:Directory<BTreeSet<usize>>}
impl Reads{fn forget(&mut self,_:usize){}}
struct Row{identity:String}
struct Mounted{child:Child,reads:BTreeSet<usize>}
enum Child{Row(usize),Space}
type IndexError=();
#[derive(Default)]
struct SizeIndex {invalidated:Vec<u64>}
impl SizeIndex {
    fn invalidate_row(&mut self,id:&str)->Result<(),IndexError>{
        self.invalidated.push(id.parse().unwrap());Ok(())
    }
}
impl List{
    fn row(&self,i:usize)->&Row{&self.items[i]}
    fn revive(&self,_:&mut SizeIndex,_:&str)->Result<(),IndexError>{unreachable!()}
    fn invalidate(&mut self,_:&mut SizeIndex)->Result<(),IndexError>{Ok(())}
}
