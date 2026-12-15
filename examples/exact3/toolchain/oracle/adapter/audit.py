"""Record completed calls in generated scratch bindings, after status checks."""
from collections import Counter
import re

# Keep this contract independent of the adapter text. Removing a whole
# adapter body must also fail the check.
CONTRACT={"xtc_"+n for n in """
cache_tree cache_install cache_names cache_stage_name cache_walk marker_read cache_fast cache_listed cache_difference admit_step
diagnostic host_kind keep_name keep_step local_checked recheck_step
local_located local_overlap local_reason local_record local_record_bound
local_require_origin payload payload_step storage_step
apart_step place_step resolve_step entered_step resolve_reason
marker_slots marker_bound marker_encode marker_decode cache_digest
transport_name transport_step transport_route transport_policy transport_ca transport_timeout transport_url http_step http_attempt roots_step roots_text bundle_step bundle_reason pem_certificates pem_error http_error http_validate_origin_url
trust_publish_checkpoint_error trust_publish_parse_checkpoint trust_publish_format_checkpoint
http_reason release_pin release_time release_observe release_signed_message release_is_valid_semver_label release_signature_hex release_decode release_read_step release_read_reason release_verify_head release_parse_record release_stage release_archives_step
""".split()}

def instrument(bindings,src):
    required=set()
    for module in ['payload','local','cache','xtc_storage','installer','xtc_resolver','fetch','http','release','xtc_transport','trust_publish','xtc_signing']:
        required.update(re.findall(r'\bxtc::(xtc_\w+)\(', (src/(module+'.rs')).read_text()))
    data=bindings.read_text()
    names=set()
    def binding(match):
        name=match.group(2)
        names.add(name)
        return match.group(1)+f'\n    crate::xtc::xtc_call_log("{name}");'
    data=re.sub(r'(let st = unsafe \{ laser_(xtc_\w+)\(.*?\n    LaserError::from_status\(st\)\?;)',binding,data)
    assert required==CONTRACT,(CONTRACT-required,required-CONTRACT)
    assert required<=names,required-names
    data+="""
fn xtc_call_log(name:&str) {
    use std::io::Write;
    if let Some(path)=std::env::var_os("XTC_SYMBOLS") {
        let mut out=std::fs::OpenOptions::new().append(true).open(path).unwrap();
        let record=format!("{name}\\n");
        out.write_all(record.as_bytes()).unwrap();
        if std::thread::current().name()==Some("fetch::tests::requests_use_the_published_object_names") {
            if let Some(file)=std::env::var_os("XTC_FETCH_SYMBOLS") {
                let mut sink=std::fs::OpenOptions::new().append(true).open(file).unwrap();
                sink.write_all(record.as_bytes()).unwrap();
            }
        }
    }
}
"""
    (src/'xtc.rs').write_text(data)
    return required

def audit(path,required):
    counts=Counter(path.read_text().splitlines())
    def missing(seen):
        return sorted(required-set(seen))
    # A stock-only result and every individual omitted entry must fail
    # this audit, even if Cargo returns success and all answers agree.
    assert required and set(missing([]))==required
    for symbol in required:
        assert missing(required-{symbol})==[symbol]
    return dict(symbols=dict(sorted(counts.items())),unreached=missing(counts),
                controls=len(required)+1)
