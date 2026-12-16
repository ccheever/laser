"""Record completed calls in generated scratch bindings, after status checks."""
from collections import Counter
import hashlib,re

# Keep this contract independent of the adapter text. Removing a whole
# adapter body must also fail the check.
CONTRACT={"xtc_"+n for n in """
publish_durable publish_lookup publish_frame publish_held publish_staged trust_step receipt_install backup_receipt backup_ack backup_check ledger_next ledger_line ledger_accept publish_floor publish_stage stage_text record_path publish_clock publish_freshness qualify_hex qualify_command qualify_legs publish_backup publish_receipt publish_covered publish_name publish_step publish_main
cache_tree cache_install cache_names cache_stage_name cache_walk marker_read cache_fast cache_listed cache_difference admit_step
diagnostic host_kind keep_name keep_step local_checked recheck_step
local_located local_overlap local_reason local_record local_record_bound
local_require_origin payload payload_step storage_step
apart_step place_step place_add place_get place_chain cache_pack cache_payload resolve_step entered_step resolve_reason
marker_slots marker_bound marker_encode marker_decode cache_digest
transport_name transport_step transport_remaining transport_route transport_policy transport_ca transport_timeout transport_url http_step http_attempt roots_step roots_text bundle_step bundle_reason pem_certificates pem_error http_error http_validate_origin_url
archive_gzip archive_retention archive_live archive_digest archive_entry archive_hex archive_safe archive_executable archive_compress archive_windows archive_plan bootstrap archive_manifest archive_pin archive_tar archive_json unpack_step parts_install part_lookup parts_for parts_directory
enroll_app enroll_stamp trust_bridge_decode trust_bridge_encode signer_load signer_name publish_record_hash publish_record_of publish_pages publish_page_name catalog_verified catalog_keys catalog_anchor catalog_step catalog_row catalog_number catalog_digest catalog_validity catalog_title catalog_line
state_load state_reason client_confirm client_step client_exchange update_age update_receipt update_text trust_bridge_head
origin_digest origin_bound origin_signer origin_finish origin_forward origin_scan origin_stage origin_marker origin_merge origin_clock
trust_publish_threshold trust_publish_verify_origin trust_publish_checkpoint_error trust_publish_parse_checkpoint trust_publish_format_checkpoint
http_reason release_pin release_time release_observe release_signed_message release_is_valid_semver_label release_signature_hex release_decode release_read_step release_read_reason release_verify_head release_parse_record release_stage release_archives_step
""".split()}

def instrument(bindings,src):
    required=set()
    for module in ['payload','local','cache','xtc_storage','installer','xtc_resolver','fetch','http','release','xtc_transport','trust_publish','xtc_signing','lib','parts','xtc_archive','xtc_retention','xtc_participants','xtc_unpack','trust_publish_install','trust_publish_origin','xtc_origin','xtc_guard','xtc_client','cache_update','app_exchange','trust_bridge','update','xtc_catalog','catalog','xtc_publish','origin','ledger','publish_main','publish','qualification','backup','trust_ledger']:
        required.update(re.findall(r'\bxtc::(xtc_\w+)\(', (src/(module+'.rs')).read_text()))
    # Cargo can reuse a test executable from a different overlay with
    # the same workspace-relative paths. Bind every call to this graph.
    digest=hashlib.sha256((bindings.parent/'libxtc.a').read_bytes())
    for f in sorted(src.rglob('*.rs')):
        digest.update(str(f.relative_to(src)).encode()+b'\0'+hashlib.sha256(f.read_bytes()).digest())
    digest.update((src.parent/'pack.py').read_bytes())
    fingerprint=digest.hexdigest()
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
        let tagged=format!("XTC_FINGERPRINT {record}");
        out.write_all(tagged.as_bytes()).unwrap();
        if name=="xtc_archive_compress" {
            if let Some(file)=std::env::var_os("XTC_COMPRESS_CALLS") {
                let mut sink=std::fs::OpenOptions::new().append(true).open(file).unwrap();
                writeln!(sink,"{}",std::thread::current().name().unwrap_or("unnamed")).unwrap();
            }
        }
        if std::thread::current().name()==Some("fetch::tests::requests_use_the_published_object_names") {
            if let Some(file)=std::env::var_os("XTC_FETCH_SYMBOLS") {
                let mut sink=std::fs::OpenOptions::new().append(true).open(file).unwrap();
                sink.write_all(record.as_bytes()).unwrap();
            }
        }
    }
}
"""
    (src/'xtc.rs').write_text(data.replace('XTC_FINGERPRINT',fingerprint))
    return required,fingerprint

def audit(path,required,fingerprint):
    counts=Counter()
    for line in path.read_text().splitlines():
        tag,_,name=line.partition(' ')
        if tag!=fingerprint or name not in required:
            raise ValueError('stale or unknown native call in '+str(path)+': '+line[:145])
        counts[name]+=1
    def missing(seen):
        return sorted(required-set(seen))
    # A stock-only result and every individual omitted entry must fail
    # this audit, even if Cargo returns success and all answers agree.
    assert required and set(missing([]))==required
    for symbol in required:
        assert missing(required-{symbol})==[symbol]
    return dict(artifact_sha256=fingerprint,symbols=dict(sorted(counts.items())),unreached=missing(counts),
                controls=len(required)+1)
