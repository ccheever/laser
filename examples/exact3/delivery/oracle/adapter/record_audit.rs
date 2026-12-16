// Fields of the generated DelRelease correspond to the private Rust
// Release. Use its pinned derived Eq as the oracle for both selections.
use super::{Seed,ReleaseId,Schema};
use delivery_k::record::{DelRelease,del_match_recovery,del_restore_boot};
use super::BlobDigest;
include!(env!("RELEASE_ORACLE"));

pub(super) fn exercise(trials:usize)->[usize;2] {
    let mut random=Seed(0x9588c3b0fcb87f12);
    let mut counts=[0usize;2];
    for i in 0..trials {
        let mut bytes=[0u8;256];
        for byte in &mut bytes[..128] {*byte=random.next() as u8;}
        bytes.copy_within(..128,128);
        let mut original=[None;4];
        let mut rows=[DelRelease::default();4];
        for lane in 0..2 {
            let at=lane*64;
            let a=Release{
                id:ReleaseId{sequence:random.next() as u64,manifest_sha256:bytes[at..at+32].try_into().unwrap()},
                schema:Schema{min_read:random.next() as u32,max_read:random.next() as u32,writes:random.next() as u32},
                envelope_sha256:bytes[at+32..at+64].try_into().unwrap(),
                envelope_bytes:random.next() as u64,manifest_bytes:random.next() as u64,
            };
            let mut b=a;
            let edit=random.next()%14;
            match edit{
                1=>b.id.sequence^=1,
                2=>b.schema.min_read^=1,
                3=>b.schema.max_read^=1,
                4=>b.schema.writes^=1,
                5=>b.envelope_bytes^=1,
                6=>b.manifest_bytes^=1,
                7=>b.id.manifest_sha256[random.next()%32]^=1,
                8=>b.envelope_sha256[random.next()%32]^=1,
                _=>{}
            }
            original[lane]=(edit!=9 && edit!=11).then_some(a);
            original[lane+2]=(edit!=10 && edit!=11).then_some(b);
            bytes[at+128..at+160].copy_from_slice(&b.id.manifest_sha256);
            bytes[at+160..at+192].copy_from_slice(&b.envelope_sha256);
            for (j,r) in [(lane,a),(lane+2,b)] {
                rows[j]=DelRelease{present:original[j].is_some() as u64,sequence:r.id.sequence,
                    low:r.schema.min_read.into(),high:r.schema.max_read.into(),writes:r.schema.writes.into(),
                    envelope:r.envelope_bytes,manifest:r.manifest_bytes};
            }
        }
        let m=del_match_recovery(&rows,&bytes).unwrap();
        assert_eq!((m&1!=0,m&2!=0),(original[0]==original[2],original[1]==original[3]),"{i} {rows:?} {bytes:?}");
        counts[0]+=1;

        let prior=random.next() as u64;
        let active=original[0].map_or(0,|r|r.id.sequence);
        let mut floor=[prior];
        if i%2==0{bytes[random.next()%32]^=1;}
        let a=&bytes[..32];
        let b=&bytes[128..160];
        let same=del_restore_boot(&mut floor,active,a,b).unwrap();
        assert_eq!((same,floor[0]),(a==b,if a==b{prior.max(active)}else{prior}),"{i} {prior} {active} {a:?} {b:?}");
        counts[1]+=1;
    }
    counts
}
