// Use the pin's actual weighted subsequence on independently assembled
// places. The production adapter receives only untrimmed child arrays.
fn check_gaps() -> usize {
    let mut seed=0x4126fed321u64;
    let mut draw=||{seed^=seed<<13;seed^=seed>>7;seed^=seed<<17;seed as usize};
    let mut checked=0;
    for case in 0..16384 {
        let n=if case==0 {4096} else {draw()%65};
        let old=(0..n as u32).map(|x|x.wrapping_mul(0x9e3779b9)).collect::<Vec<_>>();
        let retired=(0..n).map(|_|(draw()%5==0) as u8).collect::<Vec<_>>();
        let mut new=old.iter().enumerate().filter_map(|(j,&id)|(retired[j]==0).then_some(id)).collect::<Vec<_>>();
        for i in 0..draw()%9 {new.push(((n+i) as u32).wrapping_mul(0x9e3779b9));}
        let m=new.len();
        for i in (1..m).rev(){let j=draw()%(i+1);new.swap(i,j);}
        let map=old.iter().enumerate().map(|(i,&id)|(id,i)).collect::<std::collections::BTreeMap<_,_>>();
        let facts=new.iter().map(|x|(draw()%3==0) as u8 | ((!map.contains_key(x) as u8)<<1)).collect::<Vec<_>>();
        let first=old.iter().zip(&new).take_while(|(x,y)|x==y).count();
        let last=old.iter().rev().zip(new.iter().rev()).take(n.min(m)-first).take_while(|(x,y)|x==y).count();
        let places=new[first..m-last].iter().map(|x|map.get(x).map(|&j|j-first)).collect::<Vec<_>>();
        let heavy=1+places.len() as u64;
        let keep=heaviest_increasing(&places, |i|if facts[first+i]&1!=0 {heavy}else{1},n-last-first);
        let mut expected=Vec::new();
        let (mut a,mut b)=(first,first);
        for (i,v) in places.iter().enumerate().filter(|(i,_)|keep[*i]).map(|(i,p)|(i+first,p.unwrap()+first))
            .chain([(m-last,n-last)]) {
            if a!=v || b!=i {expected.extend([a as u32,v as u32,b as u32,i as u32]);}
            a=v+1;b=i+1;
        }
        let mut result=vec![0;4*(m+1)];
        let len=k::ce_projection_gaps(&old,&new,&retired,&facts,false,&mut vec![0;m],&mut vec![0;m],
            &mut vec![0;m],&mut result).unwrap();
        assert_eq!(len as usize*4,expected.len(),"case {case} {old:?} {new:?} {facts:?}");
        assert_eq!(&result[..expected.len()],expected,"case {case} {old:?} {new:?} {facts:?}");
        checked+=1;
    }
    checked
}
