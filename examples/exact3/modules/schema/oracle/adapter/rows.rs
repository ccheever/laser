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
macro_rules! ordinal {
    ($($kind:literal $t:ty),+) => {$(
        impl Loan for $t {
            fn lend(&self,b:&mut Vec<u8>) { row(b,$kind,|b| b.extend_from_slice(&(*self as u64).to_le_bytes())); }
        }
    )+}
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
ordinal!(100 ModuleKind, 101 Target, 102 DistributionProfile, 103 ExecutionAffinity, 104 ContentionPolicy, 105 CoordinatorPolicy, 106 ViewReplayPolicy, 107 RecoveryKind, 108 ReceiptClass, 109 ActivationKind, 110 PredicateOp, 111 closure::ArtifactKind);
variants!(50, TypeRef,0 Unit,1 Bool,2 Int {min,max},3 Float {min,max},4 String {max_bytes},
          5 Bytes {max_bytes},6 Option {inner},7 List {item,max_len},8 Handle {handle_kind,borrowed},9 Named {name});
variants!(51, StreamContract,0 LatestValue {window_ms},1 Lossless {capacity},2 LossTolerant {capacity});
variants!(52, GrantSpec,0 Capability {name},1 PathPrefix {capability,arg},2 UrlOrigin {capability,arg});
variants!(53, BundleContribution,0 Entitlement {key,value,privileged},1 InfoPlist {key,value},
          2 PrivacyManifest {category,reasons},3 Xcframework {name,dynamic},4 SwiftPm {package,product,revision},
          5 AndroidPermission {name},6 AndroidForegroundService {service_type},7 AndroidMavenRepo {url},
          8 AppGroup {group_id},9 CooperativeDelegate {protocol},10 OsExtension {extension_kind,target_name},
          11 AppIntentsMetadata {module_name},12 AdapterSources {target,paths},13 AndroidManifestFragment {path,xml});
product!(10, ResourceKey,package_id,resource_name);
product!(11, FieldDecl,name,ty,optional,doc);
product!(12, ShapeDecl,name,fields,doc);
product!(13, EnumDecl,name,members,doc);
product!(14, CallbackDecl,name,args,result,budget_ms,allowed_reentrant_ops);
product!(15, OperationDecl,name,slice,affinity,sync_from_owner,args,result,errors,resources,coordinators,
         contention,retain_lease_across_callbacks,callbacks,durable,grants,requires_user_activation,requires_foreground,doc);
product!(16, PublishedValueDecl,name,slice,ty,doc);
product!(17, StreamDecl,name,slice,item,contract,grants,doc);
product!(18, ViewCommandDecl,name,args,replay,doc);
product!(19, ViewEventDecl,name,payload,doc);
product!(20, ViewDecl,name,slice,props,commands,events,grants,doc);
product!(21, ActivationRoot,id,slice,kind,prewarm_safe,delegate_hook);
product!(22, SupportPredicate,field,allowed_values);
product!(23, TargetSupport,target,supported,min_os,refusal_reason,binding,predicates,receipt_class);
product!(24, CoordinatorDecl,name,policy);
product!(25, SliceDecl,name,link_unit,shared_rust_core,host_services,grants,contributions,required_config_keys,doc);
product!(26, ProviderDecl,name,default_for_targets,targets,contributions,required_config_keys);
product!(27, ModuleSchema,package_id,kind,version,doc,allowed_profiles,coordinators,shapes,enums,slices,providers,
         operations,published_values,streams,views,activation_roots);
variants!(54, PredicateTerm,0 RequestField {field},1 ReplyField {field},2 IntLit {value},3 StrLit {value},4 BoolLit {value});
product!(28, ResponsePredicate,name,operation,lhs,op,rhs,admission);
product!(29, ProtocolSchema,schema,response_predicates);
product!(30, closure::SurfaceEntry,package_id,provider,slice,symbol_kind,view_commands,symbol_name,target_schema_digest);
product!(31, closure::ArtifactSurfaceSet,artifact_kind,artifact_id,entries,surface_digest);
product!(32, local::Release,target,surface,grants,implementations,swift_pins,protocol_routes);

impl Loan for serde_json::Value {
    fn lend(&self,b:&mut Vec<u8>) {
        use serde_json::Value::*;
        match self {
            Null => row(b,0,|_|{}),
            String(v) => v.lend(b),
            Bool(v) => v.lend(b),
            Number(v) => {
                if let Some(u)=v.as_u64() { u.lend(b); }
                else if let Some(i)=v.as_i64() { i.lend(b); }
                else { v.as_f64().unwrap().lend(b); }
            }
            Array(v) => v.lend(b),
            Object(v) => row(b,8,|b| for kv in v { kv.lend(b); }),
        }
    }
}
variants!(55,support::DeclaredSupportStatus,0 Supported{binding},1 DeclaredRefusal{reason});
product!(33,support::SupportRow,package_id,provider,slice,target,status,min_os,predicates,receipt_class,target_schema_digest);
product!(34,closure::OfflinePreflightInputs,target,cert_valid,cert_expired,cert_revoked_cached,provisioning_entitlements,
         has_app_icon,has_arm64_required_device_cap,has_privacy_manifest,has_gradle_lockfile,signed_head_bytes);
variants!(56,closure::SymbolRef,0 Operation{package_id,name},1 Stream{package_id,name},2 View{package_id,name},3 PublishedValue{package_id,name});
variants!(57,closure::EmbedMode,0 Standalone,1 SharedFramework,2 EmbedSingleAbi,3 EmbedMultiAbi{toolchain_abi});
product!(35,closure::ArtifactPlan,kind,id,reached_symbols,link_ahead_slices,opted_in_activation_roots);
product!(36,closure::AppModulePlan,app_id,target,profile,embed_mode,selected_providers,config_values,acknowledged_privileged,artifacts);

pub struct Raw<'a>(pub &'a [u8]);
impl Loan for Raw<'_> {
    fn lend(&self,b:&mut Vec<u8>){row(b,99,|b|b.extend_from_slice(self.0));}
}
