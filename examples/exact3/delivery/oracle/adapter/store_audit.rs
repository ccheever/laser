// Compare the native bindings with the pinned private serde implementations.
// Exercise the same filters as stage_update and inspect_blobs with synthetic
// host completions. The portable vectors use real files in the stock store.
use super::{Seed,Stage,SignedStage,TrustCheckpoint,ReleaseId};
use delivery_k::{store as k,handoff as h};

pub(super) fn exercise(trials:usize)->[usize;7] {
    let mut random=Seed(0xcf379114b347c695);
    let mut counts=[0usize;7];
    let mut out=[0u8;768];
    let mut src=[0;64];
    for i in 0..trials {
        for b in &mut src {*b=random.next() as u8;}
        let a:[u8;32]=src[..32].try_into().unwrap();
        let b:[u8;32]=src[32..].try_into().unwrap();
        let epoch=match i%53{0=>0,1=>u64::MAX,_=>random.next() as u64};
        let seq=random.next() as u64;
        let root=random.next() as u64;
        let size=random.next() as u64;
        let id=ReleaseId{sequence:seq,manifest_sha256:a};
        let mut other=id;
        match i%4{
            0=>other.sequence^=1,
            1=>other.manifest_sha256[random.next()%32]^=1,
            2=>other.manifest_sha256=b,
            _=>{}
        }
        let same=k::del_release_equal(seq,other.sequence,&a,&other.manifest_sha256).unwrap();
        assert_eq!(same,id==other,"{i} {id:?} {other:?}");
        counts[6]+=1;
        let stage=Stage{epoch,id,root_version:root,manifest_bytes:size,trust_sha256:b};
        let n=k::del_stage_header(epoch,seq,root,size,&a,&b,&mut out).unwrap() as usize;
        assert_eq!(&out[..n],serde_json::to_vec(&stage).unwrap(),"{i} {epoch} {id:?} {root} {size} {b:?}");
        counts[3]+=1;
        let trust=TrustCheckpoint{owner:b,digest:a,root_version:root,targets_floor:seq,time_floor:epoch};
        let n=k::del_trust_header(&b,&a,root,seq,epoch,&mut out).unwrap() as usize;
        assert_eq!(&out[..n],serde_json::to_vec(&trust).unwrap(),"{i} {root} {seq} {epoch} {src:?}");
        counts[4]+=1;
        let n=k::del_quarantine_name(epoch,&mut out).unwrap() as usize;
        assert_eq!(&out[..n],format!("quarantine-{epoch}.json").as_bytes(),"{i} {epoch}");
        counts[5]+=1;
        let automated=i%2==0;
        let present=i%4<2;
        let stamp=&src[..random.next()%65];
        let targets=&src[random.next()%65..];
        let body=SignedStage{timestamp:(automated && present).then(||stamp.to_vec()),targets:targets.to_vec()};
        let n=k::del_signed_stage(automated,present,stamp,targets,&mut out).unwrap() as usize;
        assert_eq!(&out[..n],serde_json::to_vec(&body).unwrap(),"{i} {automated} {present} {stamp:?} {targets:?}");
        counts[2]+=1;

        let mut rows=[k::DelBlob::default();8];
        let mut scan=[h::DelBlob::default();8];
        let len=random.next()%9;
        let mut reads=[None;8];
        let mut statuses=[0;8];
        for j in 0..len{
            let d0=random.next() as u64;
            let d1=random.next() as u64;
            let d2=random.next() as u64;
            let d3=random.next() as u64;
            let bytes=match j{0=>0,1=>u64::MAX,_=>random.next() as u64};
            rows[j]=k::DelBlob{d0,d1,d2,d3,bytes};
            scan[j]=h::DelBlob{d0,d1,d2,d3,bytes};
            reads[j]=match random.next()%3{0=>None,1=>Some(bytes),_=>Some(bytes^1)};
            statuses[j]=random.next()%3;
        }
        let mut job=[19,1,0,0,0,0];
        let want=rows[..len].iter().zip(reads).filter_map(|(&blob,r)|
            (!matches!(r,Some(n) if n==blob.bytes)).then_some(blob)).collect::<Vec<_>>();
        let mut op=k::del_stage(&mut job,&mut rows[..len],19,false,0,0).unwrap();
        for j in 0..len{
            assert_eq!((op,job[3]),(20,j as u64),"{i} {reads:?}");
            let r=reads[j];
            op=k::del_stage(&mut job,&mut rows[..len],op,false,r.is_some() as u64,r.unwrap_or(0)).unwrap();
        }
        assert_eq!(op,if want.is_empty(){24}else{21},"{i} {reads:?}");
        assert_eq!(&rows[..job[2] as usize],want,"{i} {reads:?}");
        counts[0]+=1;
        let want=scan[..len].iter().zip(statuses).filter_map(|(&blob,s)|(s!=0).then_some(blob)).collect::<Vec<_>>();
        let mut j=[0;3];
        let mut op=0;
        for _ in 0..18 {
            let reply=match op{
                2=>(statuses[j[1] as usize]==1) as u32,
                3=>(statuses[j[1] as usize]==2) as u32,
                _=>0,
            };
            op=h::del_inspect(&mut j,&mut scan[..len],op,reply).unwrap();
            if op==5{break;}
        }
        assert_eq!((op,j[1]),(5,len as u32),"{i} {statuses:?}");
        assert_eq!(&scan[..j[2] as usize],want,"{i} {statuses:?}");
        counts[1]+=1;
    }
    counts
}
