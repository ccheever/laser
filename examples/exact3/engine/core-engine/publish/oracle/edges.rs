// Independent primitive oracles for the two Rust operations used by publication.
use std::collections::BTreeSet;
use publish_k::{ce_publish_headers, ce_publish_node_equal};

struct Stream(u64);
impl Stream {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 as u32
    }
    fn float(&mut self) -> u32 {
        const EDGES: [u32; 16] = [
            0, 0x80000000, 1, 0x80000001, 0x007fffff, 0x00800000,
            0x3f800000, 0xbf800000, 0x7f7fffff, 0xff7fffff,
            0x7f800000, 0xff800000, 0x7f800001, 0x7fc00000, 0x7fffffff, 0xffffffff,
        ];
        match self.next()%20 {
            i @ 0..=15 => EDGES[i as usize],
            _ => self.next(),
        }
    }
    fn key(&mut self) -> (u32,u32) {
        let mut field = || match self.next()%7 {
            0 => self.next(),
            1 => u32::MAX,
            n => n-2,
        };
        (field(),field())
    }
}
fn pack(&(slot,generation): &(u32,u32)) -> u64 {
    u64::from(slot) | u64::from(generation)<<32
}
fn main() {
    for seed in [7,12345] {
        let mut rng=Stream(seed);
        let (mut equal,mut changed,mut recycled)=(0,0,0);
        let mut ordered=[0;12];
        let mut count=[0;3];
        let mut left=[0;12];
        let mut added=[0;12];
        let mut prev=BTreeSet::new();
        let mut trials=0;
        let mut store=state::HeaderStore::default();
        let (mut hits,mut removed,mut resets)=(0,0,0);
        for i in 0..1_000_000 {
            let a=rng.float();
            let b=if i%4==0 {a} else {rng.float()};
            let mut x=[0;9];
            let mut y=[0;9];
            let axis=3+(rng.next()%4) as usize;
            x[axis]=a.into();
            y[axis]=b.into();
            let same=ce_publish_node_equal(&x,&y,&[],&[]).unwrap();
            assert_eq!(same,f32::from_bits(a)==f32::from_bits(b),"{seed} {i} {a:x} {b:x}");
            equal+=u32::from(same);

            let mut keys=Vec::new();
            if i%8==1 {
                keys.extend(prev.iter().rev().copied());
            } else {
                for _ in 0..rng.next()%13 {keys.push(rng.key());}
                if keys.len()>1 && i%4==2 {keys[1]=keys[0];}
            }
            let next:BTreeSet<_>=keys.iter().copied().collect();
            let previous:Vec<_>=prev.iter().map(pack).collect();
            let resolved:Vec<_>=keys.iter().map(pack).collect();
            // Keep stale words in the unused output suffix across trials.
            assert!(ce_publish_headers(&previous,&resolved,&mut ordered,&mut left,&mut added,&mut count).unwrap());
            let current=&ordered[..count[2] as usize];
            assert!(current.iter().copied().eq(next.iter().map(pack)),"order {seed} {i}");
            let leaving=left[..count[0] as usize].iter().map(|&j| previous[j as usize]);
            let entering=added[..count[1] as usize].iter().map(|&j| current[j as usize]);
            assert!(leaving.eq(prev.difference(&next).map(pack)),"leaving {seed} {i}");
            assert!(entering.eq(next.difference(&prev).map(pack)),"entering {seed} {i}");
            changed+=u32::from(prev!=next);
            recycled+=u32::from(prev.difference(&next).any(|old|next.difference(&prev).any(|new|new.0==old.0)));
            let change=store.publish_headers(&resolved);
            assert_eq!(change.is_some(),next!=prev,"membership {seed} {i}");
            if let Some((gone,added))=change {
                assert!(gone.into_iter().eq(prev.difference(&next).map(pack)));
                assert!(added.into_iter().eq(next.difference(&prev).map(pack)));
            }
            prev=next;
            let (slot,generation)=if i%3==0 {rng.key()} else {keys.first().copied().unwrap_or((0,0))};
            let id=exact_core::SlotId{slot,generation};
            let present=prev.contains(&(slot,generation));
            assert_eq!(store.contains(&id),present);
            hits+=u32::from(present);
            if i%4==2 {
                assert_eq!(store.remove(&id),prev.remove(&(slot,generation)));
                removed+=u32::from(present);
            }
            if i%113==0 {
                store.clear();
                prev.clear();
                resets+=1;
            }
            assert_eq!(store.is_empty(),prev.is_empty());
            trials+=1;
        }
        println!("{seed} {trials} {equal} {changed} {recycled} {hits} {removed} {resets}");
    }
}
