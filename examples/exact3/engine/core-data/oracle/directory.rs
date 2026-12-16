include!(env!("CD_DIRECTORY"));

fn main() {
    use std::collections::{BTreeMap, BTreeSet};
    let mut s = host::Session::new(2).unwrap();
    for i in 0..2 { s.create(i).unwrap(); }
    assert_eq!(s.bind_plan(0, &[1], &[1], &[], true), Ok(false));
    assert_eq!(s.signature(0,1), Ok(u32::MAX));
    let names = [u32::MAX, 1, 3, 1, 0, 8];
    let fetches = [1, 2, 5, 3, 0, 4];
    let slots = [1, u32::MAX, 0, 1, 10, 5];
    for i in 0..2 {
        assert_eq!(s.bind_plan(i,&names,&fetches,&slots,i==0),Ok(true));
        assert_eq!(s.bind_plan(i,&[],&[],&[],false),Ok(false));
    }
    let by_name: BTreeMap<_,_> = fetches.iter().enumerate()
        .map(|(i,&src)|(names[src as usize],i as u32)).collect();
    let by_slot: BTreeMap<_,_> = slots.into_iter().enumerate().map(|(i,id)|(id,i as u32)).collect();
    for k in [0,1,2,3,4,5,8,9,u32::MAX] {
        assert_eq!(s.signature(0,k),Ok(names.iter().position(|&v|v==k).map_or(u32::MAX,|i|i as u32)));
        assert_eq!(s.fetch_row(0,k),Ok(*by_name.get(&k).unwrap_or(&u32::MAX)));
    }
    let writes = [5,1,1,u32::MAX,20,0,10,0];
    let mut out = [99;8];
    assert_eq!(s.assignments(0,&writes,&mut out[..7]),Ok(u32::MAX));
    assert_eq!(out,[99;8]);
    assert_eq!(s.assignments(1,&writes,&mut out),Ok(0));
    let ids: BTreeSet<_> = writes.iter().filter_map(|k|by_slot.get(k).copied()).collect();
    let n=s.assignments(0,&writes,&mut out).unwrap() as usize;
    assert_eq!(&out[..n],ids.into_iter().collect::<Vec<_>>());
    assert_eq!(s.assignments(0,&[],&mut []),Ok(0));
    let mut row = [8, u64::MAX, u32::MAX as u64, u32::MAX as u64, 1, 1, 33, 44, 2, 1,
                   u64::MAX, 2, u64::MAX, u32::MAX as u64, 1, u64::MAX];
    assert_eq!(s.put_live(0,&row),Ok(false));
    assert_eq!(s.reserve_live(0,u64::MAX),Ok(false));
    assert_eq!(s.reserve_live(0,4),Ok(true));
    assert_eq!(s.put_live(0,&row[..15]),Ok(false));
    for field in [2,3,4,5,8,9,11,13,14] {
        let mut bad = row;
        bad[field]+=1;
        assert_eq!(s.put_live(0,&bad),Ok(false));
    }
    for ticket in [8,0,u64::MAX,7] {
        row[0]=ticket;
        assert_eq!(s.put_live(0,&row),Ok(true));
    }
    assert_eq!(s.live_len(0),Ok(4));
    assert_eq!(s.live_len(1),Ok(0));
    row[12]=45;
    assert_eq!(s.put_live(0,&row),Ok(true));
    let mut dst=[99;16];
    assert_eq!(s.live_at(0,4,&mut dst),Ok(false));
    assert_eq!(s.live_ids(0,&mut dst[..3]),Ok(false));
    assert_eq!(s.get_live(0,&row[..10],&mut dst),Ok(false));
    assert_eq!(s.get_live(1,&row[..11],&mut dst),Ok(false));
    assert_eq!(s.get_live(0,&row[..11],&mut dst[..15]),Ok(false));
    for i in 0..11 {
        let mut other = row;
        other[i]^=1;
        assert_eq!(s.get_live(0,&other[..11],&mut dst),Ok(false));
    }
    assert_eq!(s.take_live(0,1,&mut dst),Ok(false));
    assert_eq!(s.take_live(0,7,&mut dst[..15]),Ok(false));
    assert_eq!(dst,[99;16]);
    assert_eq!(s.live_ids(0,&mut dst[..4]),Ok(true));
    assert_eq!(dst[..4],[0,7,8,u64::MAX]);
    assert_eq!(s.get_live(0,&row[..11],&mut dst),Ok(true));
    assert_eq!(dst,row);
    assert_eq!(s.take_live(0,7,&mut dst),Ok(true));
    assert_eq!(dst,row);
    assert_eq!(s.live_len(0),Ok(3));
    for (i,ticket) in [0,8,u64::MAX].into_iter().enumerate() {
        assert_eq!(s.live_at(0,i as u32,&mut dst),Ok(true));
        assert_eq!(dst[0],ticket);
        assert_eq!(dst[12],u64::MAX);
    }
    for ticket in [0,u64::MAX,8] { assert_eq!(s.take_live(0,ticket,&mut dst),Ok(true)); }
    assert_eq!(s.take_live(0,8,&mut dst),Ok(false));
    let mut ids=[99;4];
    assert_eq!(s.number_ticket(0,4),Ok(u32::MAX));
    assert_eq!(s.numbering_len(0),Ok(0));
    assert_eq!(s.ticket_pairs(0,&mut dst,&mut ids),Ok(false));
    s.destroy(0).unwrap();
    s.create(0).unwrap();
    assert_eq!(s.ticket_pairs(0,&mut [],&mut []),Ok(true));
    for (id,n) in [(7,0),(5,1),(7,0),(u64::MAX,2),(0,3),(5,1)] {
        assert_eq!(s.number_ticket(0,id),Ok(n));
    }
    assert_eq!(s.bind_plan(0,&[],&[],&[],false),Ok(false));
    assert_eq!(s.numbering_len(0),Ok(4));
    assert_eq!(s.ticket_pairs(0,&mut dst[..3],&mut ids),Ok(false));
    assert_eq!(s.ticket_pairs(0,&mut dst,&mut ids[..3]),Ok(false));
    assert_eq!(ids,[99;4]);
    assert_eq!(s.ticket_pairs(0,&mut dst[..4],&mut ids),Ok(true));
    assert_eq!(dst[..4],[0,5,7,u64::MAX]);
    assert_eq!(ids,[3,1,0,2]);
    assert_eq!(s.issue_order(0,&[1],&mut []),Ok(false));
    assert_eq!(s.issue_order(0,&[],&mut []),Ok(true));
    assert_eq!(s.issue_order(0,&[9,u64::MAX,9,0],&mut ids),Ok(true));
    assert_eq!(ids,[3,0,2,1]);
    assert_eq!(s.member_size(0,0),Ok(u32::MAX));
    assert_eq!(s.copy_member(0,0,&mut []),Ok(u32::MAX));
    assert_eq!(s.visit_member(0,b""),Ok(u32::MAX));
    assert_eq!(s.put_member(0,b"",u32::MAX,true),Ok(false));
    let mut sorted=BTreeMap::new();
    for (i,key) in [b"z".as_slice(),b"ab",b"a",b"",b"a\0",b"\xff",b"abc"].into_iter().enumerate(){
        assert_eq!(s.put_member(0,key,i as u32,false),Ok(true));
        assert_eq!(s.put_member(0,key,7,true),Ok(false));
        sorted.insert(key,i as u32);
    }
    assert_eq!(s.member_count(0),Ok(7));
    assert_eq!(s.member_count(1),Ok(0));
    assert_eq!(s.copy_member(0,1,&mut []),Ok(u32::MAX));
    for (i,(key,id)) in sorted.into_iter().enumerate(){
        let mut bytes=vec![0;s.member_size(0,i as u32).unwrap() as usize];
        assert_eq!(s.copy_member(0,i as u32,&mut bytes),Ok(id));
        assert_eq!(bytes,key);
        if i%2==0 { assert_eq!(s.visit_member(0,key),Ok(id)); }
    }
    assert_eq!(s.visit_member(0,b"aa"),Ok(u32::MAX));
    assert_eq!(s.sweep_members(0,&mut ids),Ok(u32::MAX));
    let mut gone=[99;7];
    assert_eq!(s.sweep_members(0,&mut gone),Ok(3));
    assert_eq!(gone[..3],[2,1,0]);
    assert_eq!(s.sweep_members(0,&mut gone),Ok(4));
    assert_eq!(gone[..4],[3,4,6,5]);
    assert_eq!(s.sweep_members(0,&mut []),Ok(0));
    for i in 0..2 { s.destroy(i).unwrap(); }
    println!("CD_DIRECTORY 2");
}
