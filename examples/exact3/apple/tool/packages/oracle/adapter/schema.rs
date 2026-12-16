// A typed loan in declaration order. Each record, collection and scalar
// includes its byte extent so siblings can be visited without recursion.
use exact_module_schema::*;
use std::collections::{BTreeMap, BTreeSet};
pub trait Loan {
    fn lend(&self, b: &mut Vec<u8>);
    fn ms_bytes(&self) -> Vec<u8> {
        let mut b = Vec::new();
        self.lend(&mut b);
        b
    }
}
fn row(b: &mut Vec<u8>, tag: u8, write: impl FnOnce(&mut Vec<u8>)) {
    let at = b.len();
    b.extend_from_slice(&[0, 0, 0, 0, tag]);
    write(b);
    let n = u32::try_from(b.len() - at - 4).unwrap();
    b[at..at+4].copy_from_slice(&n.to_le_bytes());
}
impl Loan for str {
    fn lend(&self, b: &mut Vec<u8>) { row(b, 1, |b| b.extend_from_slice(self.as_bytes())); }
}
impl Loan for String {
    fn lend(&self, b: &mut Vec<u8>) { self.as_str().lend(b) }
}
impl<T: Loan + ?Sized> Loan for &T {
    fn lend(&self, b: &mut Vec<u8>) { (**self).lend(b) }
}
impl<T: Loan> Loan for Box<T> {
    fn lend(&self, b: &mut Vec<u8>) { (**self).lend(b) }
}
impl<T: Loan> Loan for Option<T> {
    fn lend(&self, b: &mut Vec<u8>) {
        match self { None => row(b,0,|_|{}), Some(v) => v.lend(b) }
    }
}
macro_rules! number {
    ($t:ty, $k:literal, $v:ty) => {
        impl Loan for $t {
            fn lend(&self, b: &mut Vec<u8>) {
                let value: $v = (*self).into();
                row(b, $k, |b| b.extend_from_slice(&value.to_le_bytes()));
            }
        }
    }
}
number!(bool,3,u8);
number!(u32,2,u64);
number!(u64,2,u64);
impl Loan for usize {
    fn lend(&self, b: &mut Vec<u8>) {
        u64::try_from(*self).expect("schema count exceeds u64").lend(b)
    }
}
number!(i64,4,i64);
number!(f64,5,f64);

impl<T: Loan> Loan for [T] {
    fn lend(&self, b: &mut Vec<u8>) { row(b,6,|b| for x in self { x.lend(b) }); }
}
impl<T: Loan> Loan for Vec<T> {
    fn lend(&self, b: &mut Vec<u8>) { self.as_slice().lend(b); }
}
impl<T: Loan> Loan for BTreeSet<T> {
    fn lend(&self, b: &mut Vec<u8>) { row(b,6,|b| for x in self { x.lend(b) }); }
}
impl<K: Loan,V: Loan> Loan for BTreeMap<K,V> {
    fn lend(&self, b: &mut Vec<u8>) { row(b,6,|b| for kv in self { kv.lend(b) }); }
}
macro_rules! tuple {
    ($($i:tt $t:ident),+) => {
        impl<$($t: Loan),+> Loan for ($($t,)+) {
            fn lend(&self,b:&mut Vec<u8>) { row(b,7,|b| { $(self.$i.lend(b);)+ }); }
        }
    }
}
tuple!(0 A,1 B);
tuple!(0 A,1 B,2 C);
tuple!(0 A,1 B,2 C,3 D);
tuple!(0 A,1 B,2 C,3 D,4 E);
macro_rules! product {
    ($kind:literal, $t:ty, $($field:ident),+) => {
        impl Loan for $t {
            fn lend(&self,b:&mut Vec<u8>) { row(b,$kind,|b| { $(self.$field.lend(b);)+ }); }
        }
    }
}
macro_rules! variants {
    ($kind:literal, $t:ty, $($tag:literal $variant:ident $( { $($field:ident),+ } )?),+) => {
        impl Loan for $t {
            fn lend(&self,b:&mut Vec<u8>) {
                row(b,$kind,|b| match self {
                    $(Self::$variant $( { $($field),+ } )? => {
                        ($tag as u32).lend(b);
                        $($( $field.lend(b); )+)?
                    }),+
                })
            }
        }
    }
}
variants!(50, TypeRef,0 Unit,1 Bool,2 Int {min,max},3 Float {min,max},4 String {max_bytes},
          5 Bytes {max_bytes},6 Option {inner},7 List {item,max_len},8 Handle {handle_kind,borrowed},9 Named {name});
variants!(51, StreamContract,0 LatestValue {window_ms},1 Lossless {capacity},2 LossTolerant {capacity});
product!(11, FieldDecl,name,ty,optional);
product!(12, ShapeDecl,name,fields);
product!(13, EnumDecl,name,members);
product!(14, CallbackDecl,name,args,result);
product!(16, PublishedValueDecl,name,slice,ty);
product!(17, StreamDecl,name,slice,item,contract);
product!(18, ViewCommandDecl,name,args);
product!(19, ViewEventDecl,name,payload);
product!(20, ViewDecl,name,slice,props,commands,events);

// Preserve the schema column numbers. Null pads columns these emitters do not read.
fn pad(b:&mut Vec<u8>,n:usize){for _ in 0..n {row(b,0,|_|{});}}
impl Loan for OperationDecl {
    fn lend(&self,b:&mut Vec<u8>){
        row(b,15,|b|{
            self.name.lend(b);
            self.slice.lend(b);
            pad(b,2);
            self.args.lend(b);
            self.result.lend(b);
            pad(b,5);
            self.callbacks.lend(b);
            pad(b,2);
            self.requires_user_activation.lend(b);
        })
    }
}
impl Loan for ModuleSchema {
    fn lend(&self,b:&mut Vec<u8>){
        row(b,27,|b|{
            pad(b,6);
            self.shapes.lend(b);
            self.enums.lend(b);
            pad(b,2);
            self.operations.lend(b);
            self.published_values.lend(b);
            self.streams.lend(b);
            self.views.lend(b);
        })
    }
}
pub fn schema_bytes(schema:&ModuleSchema,module:&str,stem:&str)->Vec<u8>{
    (schema,"core",module,stem).ms_bytes()
}

pub fn surface(schema:&ModuleSchema,id:&str,module:&str,stem:&str,names:&[String])->Vec<u8>{
    let mut files=Vec::new();
    for item in &schema.slices[0].contributions {
        if let BundleContribution::AdapterSources{target,paths}=item{
            files.push((*target as u32,paths));
        }
    }
    (schema,"core",module,stem,(id,names,files)).ms_bytes()
}
