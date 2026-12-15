from setup import checkout,tree
import re
host=checkout('stock')
source='#![allow(unused)]\n'
for test in ['scene_projection','hardening_1222']:
    data=(tree/f'sdui/host/tests/{test}.rs').read_text()
    names=re.findall(r'#\[test\]\s+fn (\w+)\(',data)
    # Exercise each fixture in order against the untouched library. Tap
    # frame construction in this copy only. The integration uses originals.
    data=re.sub(r'(?<![:\w])((?:try_)?encode_frame)\(',r'crate::tap_\1(',data)
    for i,name in enumerate(["fp_scene","sb_scene","scene"]):
        if i==2:
            marker="fn seeded_prj1_truncates_utf8"
            if marker not in data: continue
            pos=data.index(marker)
        else: pos=0
        data=data[:pos]+data[pos:].replace(name+".to_prj1_bytes(None, 0)",f"crate::tap_prj(&{name},{i})")
    if test=='scene_projection':
        # This case calls Rust core directly after opening the host. Record
        # its actual two verdicts and post-rollback charges in the tap copy.
        start=data.index('fn seeded_host_quota_and_cross_arena')
        stop=data.index('\n}',start)
        body=data[start:stop]
        samples=re.findall(r'(?:create_text\(|StringProperty::Label, )"([^"]*)"',body)
        limits=re.search(r'max_slots: (\d+),\s+max_bytes: (\d+)',body)
        assert len(samples)==4 and limits
        ins=r'''
    let verdict=|v:&Result<(),CoreVerdict>|match v {
        Ok(())=>0,Err(CoreVerdict::Refused(RefusalCause::Fault(CoreFault::StaleScope)))=>1,
        Err(CoreVerdict::Refused(RefusalCause::Fault(CoreFault::BudgetExceeded)))=>2,
        _=>panic!("unrecorded verdict")
    };
    println!("\tif not sh_quota_fixture(owner: {},wrong: {},create: {},label: {},slots: SLOTS,bytes: BYTES,cross: {},over: {},live: {},used: {}): return false",
        INPUTS,verdict(&cross),verdict(&over),host.arenas.live_slots(SubArenaId(2)),host.arenas.bytes_used(SubArenaId(2)));
'''
        ins=ins.replace('INPUTS',','.join('crate::literal(b"'+x+'")' for x in samples))
        data=data[:stop]+ins.replace('SLOTS',limits[1]).replace('BYTES',limits[2])+data[stop:]
    data=data.replace('#[test]' ,'').replace('fn build_', 'pub fn build_')
    source+='mod '+test+' {\n'+data+'\npub fn cases(){\n'
    for name in names:
        source+=f'crate::capture("{name}",{name});\n'
    source+='}\n}\n'
for file in ['record','leaf','chart','prj','state','capture']:
    source+=open('oracle/'+file+'.rs').read()
(host/'examples/sh_record.rs').write_text(source)
