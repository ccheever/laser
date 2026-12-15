// A typed loan in declaration order. Each record, collection and scalar
// includes its byte extent so siblings can be visited without recursion.
use crate::*;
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
                row(b, $k, |b| b.extend_from_slice(&(*self as $v).to_le_bytes()));
            }
        }
    }
}
number!(bool,3,u8);
number!(u32,2,u64);
number!(u64,2,u64);
number!(usize,2,u64);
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
    ($t:ty, $($field:ident),+) => {
        impl Loan for $t {
            fn lend(&self,b:&mut Vec<u8>) { row(b,7,|b| { $(self.$field.lend(b);)+ }); }
        }
    }
}
macro_rules! ordinal {
    ($($t:ty),+) => {$(
        impl Loan for $t {
            fn lend(&self,b:&mut Vec<u8>) { (*self as u32).lend(b); }
        }
    )+}
}
macro_rules! variants {
    ($t:ty, $($tag:literal $variant:ident $( { $($field:ident),+ } )?),+) => {
        impl Loan for $t {
            fn lend(&self,b:&mut Vec<u8>) {
                row(b,7,|b| match self {
                    $(Self::$variant $( { $($field),+ } )? => {
                        ($tag as u32).lend(b);
                        $($( $field.lend(b); )+)?
                    }),+
                })
            }
        }
    }
}
ordinal!(ModuleKind,Target,DistributionProfile,ExecutionAffinity,ContentionPolicy,CoordinatorPolicy,
         ViewReplayPolicy,RecoveryKind,ReceiptClass,ActivationKind,PredicateOp,closure::ArtifactKind);
variants!(TypeRef,0 Unit,1 Bool,2 Int {min,max},3 Float {min,max},4 String {max_bytes},
          5 Bytes {max_bytes},6 Option {inner},7 List {item,max_len},8 Handle {handle_kind,borrowed},9 Named {name});
variants!(StreamContract,0 LatestValue {window_ms},1 Lossless {capacity},2 LossTolerant {capacity});
variants!(GrantSpec,0 Capability {name},1 PathPrefix {capability,arg},2 UrlOrigin {capability,arg});
variants!(BundleContribution,0 Entitlement {key,value,privileged},1 InfoPlist {key,value},
          2 PrivacyManifest {category,reasons},3 Xcframework {name,dynamic},4 SwiftPm {package,product,revision},
          5 AndroidPermission {name},6 AndroidForegroundService {service_type},7 AndroidMavenRepo {url},
          8 AppGroup {group_id},9 CooperativeDelegate {protocol},10 OsExtension {extension_kind,target_name},
          11 AppIntentsMetadata {module_name},12 AdapterSources {target,paths},13 AndroidManifestFragment {path,xml});
product!(ResourceKey,package_id,resource_name);
product!(FieldDecl,name,ty,optional,doc);
product!(ShapeDecl,name,fields,doc);
product!(EnumDecl,name,members,doc);
product!(CallbackDecl,name,args,result,budget_ms,allowed_reentrant_ops);
product!(OperationDecl,name,slice,affinity,sync_from_owner,args,result,errors,resources,coordinators,
         contention,retain_lease_across_callbacks,callbacks,durable,grants,requires_user_activation,requires_foreground,doc);
product!(PublishedValueDecl,name,slice,ty,doc);
product!(StreamDecl,name,slice,item,contract,grants,doc);
product!(ViewCommandDecl,name,args,replay,doc);
product!(ViewEventDecl,name,payload,doc);
product!(ViewDecl,name,slice,props,commands,events,grants,doc);
product!(ActivationRoot,id,slice,kind,prewarm_safe,delegate_hook);
product!(SupportPredicate,field,allowed_values);
product!(TargetSupport,target,supported,min_os,refusal_reason,binding,predicates,receipt_class);
product!(CoordinatorDecl,name,policy);
product!(SliceDecl,name,link_unit,shared_rust_core,host_services,grants,contributions,required_config_keys,doc);
product!(ProviderDecl,name,default_for_targets,targets,contributions,required_config_keys);
product!(ModuleSchema,package_id,kind,version,doc,allowed_profiles,coordinators,shapes,enums,slices,providers,
         operations,published_values,streams,views,activation_roots);
variants!(PredicateTerm,0 RequestField {field},1 ReplyField {field},2 IntLit {value},3 StrLit {value},4 BoolLit {value});
product!(ResponsePredicate,name,operation,lhs,op,rhs,admission);
product!(ProtocolSchema,schema,response_predicates);
product!(closure::SurfaceEntry,package_id,provider,slice,symbol_kind,view_commands,symbol_name,target_schema_digest);
product!(closure::ArtifactSurfaceSet,artifact_kind,artifact_id,entries,surface_digest);
product!(local::Release,target,surface,grants,implementations,swift_pins,protocol_routes);
