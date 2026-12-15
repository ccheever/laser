# Keep Rust data declarations as the public ABI. Replace operations with
# marshalling into the JSON protocol and back into those same Rust types.
def method(code,name,body):
    return replace(code,name+'(',body)
def top(code,name,body):
    i=code.index('pub fn '+name+'(')
    a=code.index('{',i)+1
    b=code.index('\n}',a)
    return code[:a]+'\n    '+body+code[b:]
def omit(code,first,last):
    return code[:code.index(first)]+code[code.index(last):]

cohort=src/'cohort.rs'
c=cohort.read_text().replace('use std::collections::{BTreeMap, BTreeSet};','use std::collections::BTreeMap;\nuse super::{json, forward};')
c=omit(c,'fn is_valid_sha256','/// Plan per-cohort')
c=omit(c,'fn parse_semver_tuple','/// Plan an additive')
a=c.index('{',c.index('pub fn resolve_cohort_release'))+1
b=c.index('\n}',a)
c=c[:a]+'''
    let out=forward(json!({"op":"resolve","rows":releases,"value":selector,"allow":allow_withdrawn}));
    match serde_json::from_str::<CatalogReleasePin>(&out) {
        Ok(pin)=>Ok(releases.iter().rev().find(|r|**r==pin).unwrap()),
        Err(_)=>Err(serde_json::from_str(&out).unwrap()),
    }'''+c[b:]
c=top(c,'plan_per_cohort_ota','''let out=forward(json!({"op":"ota","rows":cohorts,"value":candidate_surfaces}));
    serde_json::from_str(&out).map_err(|_|serde_json::from_str(&out).unwrap())''')
c=top(c,'plan_exact_update','''let out=forward(json!({"op":"update","from":from_version,"to":to_version,"value":manifest_json,"sources":sources}));
    serde_json::from_str(&out).map_err(|_|out)''')
cohort.write_text(c)

release=src/'release_matrix.rs'
r=release.read_text().replace('use crate::{Refusal, Result, Target};','use crate::{forward, json, error, Result, Target};')
r=method(r,'parse','''let out=forward(json!({"op":"profile","value":raw}));
        serde_json::from_str::<(Self,bool)>(&out).map(|p|p.0).map_err(|_|error(&out))''')
r=top(r,'generate_privacy_manifest','forward(json!({"op":"privacy","value":grants}))')
for name in ['plan_ios_build_mode','plan_host_target']:
    args='"op":"platform","target":target' if name=='plan_host_target' else '"op":"ios","stampable":stampable,"release":release'
    r=top(r,name,'''let out=forward(json!({ARGS,"host":host.tag(),"xcode":env.has_xcode,"sdk":env.has_android_sdk,"remote":env.has_remote_ios_host,"game":env.game_module}));
    serde_json::from_str(&out).map_err(|_|error(&out))'''.replace('ARGS',args))
release.write_text(r)
text=method(text,'parse','''let out=forward(json!({"op":"target","value":tag}));
        target_from_tag(&out)''')
i=text.index('impl ArtifactTarget')
text=text[:i]+method(text[i:],'parse','''let out=forward(json!({"op":"artifact","value":tag}));
        artifact_from_tag(&out)''')
text=method(text,'from_part_name','serde_json::from_str(&forward(json!({"op":"component","value":name}))).unwrap()')
text=method(text,'validate_pack_target','''artifact_from_tag(&forward(json!({"op":"pack","value":self,"target":target})))''')
text=method(text,'accepts_host_target','''let out=forward(json!({"op":"accepts","value":self,"target":archive_target,"host":host_target}));
        if out=="ok" {Ok(())}else{Err(error(&out))}''')
text=method(text,'new','construct_refusal(code, reason.to_string(), None)')
text=method(text,'with_remedy','construct_refusal(code, reason.to_string(), Some(remedy.to_string()))')
text=method(text,'fmt','''let out=forward(json!({"op":"refuse","code":self.code,"value":self.reason,"remedy":self.remedy}));
        let v: Json=serde_json::from_str(&out).unwrap();
        f.write_str(v[3].as_str().unwrap())''')
bridge+=(here/'types.rs').read_text()
(src/'android_sdk.rs').write_text((here/'android.rs').read_text())
# Rust const fn cannot make an ABI call. Drop const on the test-only
# interface and obtain the result from K on every invocation.
text=text.replace('pub const fn tag(', 'pub fn tag(')
text=method(text, 'tag', 'table_name("tag-at", self as usize)')
i=text.index('impl ArtifactTarget')
text=text[:i]+method(text[i:], 'tag', """let index = match self {
            Self::Host(target) => target as usize,
            Self::IosArm64 => 4,
            Self::IosSimArm64 => 5,
            Self::AndroidArm64 => 6,
            Self::Any => 7,
        };
        table_name("tag-at", index)""")
c=method(c, 'as_str', 'crate::table_name("status-at", self as usize)')
r=r.replace('pub const fn as_str(', 'pub fn as_str(').replace('pub const fn permits_native_code_ota(', 'pub fn permits_native_code_ota(')
r=method(r, 'as_str', 'crate::table_name("profile-at", self as usize)')
r=method(r, 'permits_native_code_ota', """let out = forward(json!({"op":"profile","value":self}));
        serde_json::from_str::<(String,bool)>(&out).unwrap().1""")
exec((here/'constants.py').read_text())
