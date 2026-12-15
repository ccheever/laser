mod holds;
use holds::host::Session;
fn main() {
    let mut count=0;
    let mut session=Session::new(2).unwrap();
    for row in include_str!("vectors.tsv").lines().filter(|r|r.starts_with("7\t")) {
        let data=row[2..].as_bytes().chunks_exact(8).map(|chunk|{
            let s=core::str::from_utf8(chunk).unwrap();
            u32::from_str_radix(s,16).unwrap().swap_bytes()
        }).collect::<Vec<_>>();
        let [n,mask,takes]=[data[3],data[4],data[5]];
        session.create(0).unwrap();
        session.create(1).unwrap();
        assert_eq!(session.command(0,0,n,0).unwrap(),0);
        assert_eq!(session.command(1,0,0,1).unwrap(),0);
        let mut released=vec![];
        for i in 0..n {
            if mask&(1<<i)!=0 {
                assert_eq!(session.command(0,1,i,i).unwrap(),0);
                released.push((session.command(0,1,i,64+i).unwrap()-1) as u32);
            }
            assert_eq!(session.command(1,5,0,128+i).unwrap(),0);
        }
        for j in 0..takes {
            assert_eq!(session.command(0,3,j*2,0).unwrap(),data[6+j as usize] as u64);
            assert_eq!(session.command(0,2,j*2,0).unwrap(),data[6+j as usize] as u64);
            assert_eq!(session.command(0,2,j*2,0).unwrap(),0);
        }
        loop {
            let value=session.command(0,4,0,0).unwrap();
            if value==0 {break;}
            released.push((value-1).try_into().unwrap());
        }
        if mask&1!=0 {assert_eq!(session.command(1,8,0,0).unwrap(),0);}
        assert_eq!(session.command(1,10,0,0).unwrap(),n as u64);
        for _ in 0..n {released.push((session.command(1,6,0,0).unwrap()-1) as u32);}
        if let Some(id)=session.command(1,9,0,0).unwrap().checked_sub(1) {released.push(id as u32);}
        assert_eq!(released,&data[6+takes as usize..]);
        session.destroy(0).unwrap();
        session.destroy(1).unwrap();
        count+=1;
    }
    println!("{count}");
}
