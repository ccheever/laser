"""Keep verified independent seed results while updating the affected subsets."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import sys
import tempfile
from per_seed import cases,here
import seeds

edits=seeds.edits+[
    ('wide_size','bytes: size,dirty: 0','bytes: 0,dirty: 0'),
    ('wide_count','(size/m.stride)&0xffffffff','(size/m.stride)&0'),
    ('wide_start','bounds[0]=lo','bounds[0]=0'),
    ('wide_end','bounds[1]=hi','bounds[1]=0'),
    ('wide_frontier','bounds[2]=fill','bounds[2]=old'),
    ('wide_next','part[0]=cursor+n','part[0]=cursor'),
    ('wide_offset','part[3]=offset','part[3]=0'),
    ('wide_cycle','dst[i]=src[j]','dst[i]=src[0]'),
    ('wide_charge','return width*%m.stride','return width'),
    ('wide_read','bounds[1]=stop*%m.stride','bounds[1]=stop'),
    ('wide_cut','m.bytes=as_u64(len)*%m.stride','m.bytes=as_u64(len)'),

    ('order_width','sizes[i]=as_u32(result>>32)','sizes[i]=n'),
    ('order_drop','retired=left[at].owner','retired=left[at].slot'),
    ('order_join','if verb==9: first=n','if verb==9: first=0'),
    ('order_suffix','slots[i-first]=rows[i].slot','slots[i-first]=rows[i].owner'),
    ('order_full','return used<=512 and used<=capacity','return used<512 and used<=capacity'),
    ('invalid_sign','if negative: return 0xffc00000','if negative: return 0x7fc00000'),
    ('scale_payload','dst[i]=src[i]\n\treturn true','dst[i]=0x7fc00000\n\treturn true'),
    ('mix_payload','raw=phase|0x400000','raw=0x7fc00000'),
    ('retain_bytes','held[i]=key[i]','held[i]=0'),
    ('retain_scope','tag: kind+1','tag: kind'),
    ('digest_floor','lo=mid+1\n\t\telse: hi=mid\n\treturn lo','lo=hi\n\t\telse: hi=mid\n\treturn lo'),
    ('bind_claim','directory[at]=(as_u64(digest)<<32)|as_u64(id)','directory[at]=as_u64(id)'),
    ('use_claim','row.users=as_u32(next>>32)','row.users=1'),
    ('held_insert','if insert: ranges[at]=grant','if insert: ranges[at]=ranges[at]'),
    ('held_erase','else: ranges[at]=RcPoseRange(first: 0','else: ranges[at]=RcPoseRange(first: 1'),
    ('held_lookup','rc_pose_named(held: ranges[at],wanted:)','rc_pose_named(held: wanted,wanted:)'),
]

def check(work,compiler,update=False):
    path=here/'seed-results.json'
    prior=json.loads(path.read_text())
    refused={}
    hashes={}
    controls=set()
    changed=[]
    for label,before,after,suite,digest in cases(work,compiler,edits):
        hashes[label]=digest
        controls.add(hashlib.sha256(suite.encode()).digest())
        if prior['by_seed'].get(label)==digest:
            refused[label]=prior['refused'][label]
        else:
            assert update,'stale seed '+label+' — run ./check.sh seeds'
            changed.append((label,before,after))
    if changed:
        print('Replaying',len(changed),'changed seeds',flush=True)
        with tempfile.TemporaryDirectory(dir=work) as d:
            dst=Path(d)
            for name in ['wasm.js','sweep.py','mutations.py']:
                shutil.copy(here/name,dst)
            for name in ['tests.lsrk','storage.lsrk']:
                shutil.copy(work/name,dst)
            original=seeds.edits,seeds.here
            try:
                seeds.edits,seeds.here=changed,dst
                seeds.execute(dst,compiler)
                refused.update(json.loads((dst/'seed-results.json').read_text())['refused'])
            finally:
                seeds.edits,seeds.here=original
    digest=hashlib.sha256(json.dumps(hashes,sort_keys=True).encode()).hexdigest()
    report=dict(inputs=digest,compiler=compiler,controls=len(controls),by_seed=hashes,
                refused={name:refused[name] for name in hashes})
    if update:
        path.write_text(json.dumps(report,indent=2)+'\n')
    else:
        assert report==prior,'seed record differs'
    return digest

if __name__=='__main__':
    check(Path(sys.argv[1]),os.environ['K_PIN'],True)
