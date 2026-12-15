// Feed replies only after checking K's request order. Keep the two
// externally visible ID sets separate from the opaque K relation words.
use super::ffi;
pub fn run() {
    let packet=std::fs::read("navigation.bin").unwrap();
    let mut words=packet.chunks_exact(8).map(|p|u64::from_le_bytes(p.try_into().unwrap()));
    let mut keys=[0;193];
    let mut affected=[0;16];
    let mut visits=[0;25];
    let mut edits=[0;16];
    let mut sets=[0u64;2];
    let mut steps=0;
    while let Some(flags)=words.next(){
        if flags&2!=0{keys[0]=1;sets.fill(0)}
        let n=words.next().unwrap();
        let batch=words.by_ref().take(n as usize).collect::<Vec<_>>();
        assert!(ffi::scene_index_prepare(&mut keys,&batch,flags&1!=0,flags&4!=0,&mut affected,&mut visits).unwrap());
        let n=words.next().unwrap();
        let replies=words.by_ref().take(n as usize).collect::<Vec<_>>();
        assert_eq!(visits[0],n/5*3+1);
        for (request,row) in visits[1..].chunks_exact(3).zip(replies.chunks_exact(5)){
            assert_eq!(request[0],row[0]);
        }
        assert!(ffi::scene_index_finish(&mut keys,&replies,flags&1!=0,&mut edits).unwrap());
        for (i,&e) in edits[..(n/5*2) as usize].iter().enumerate(){
            if e!=0{
                let s=&mut sets[(e&1) as usize];
                let bit=1u64<<(e>>1);
                if i%2==0{*s&=!bit}else{*s|=bit}
            }
        }
        let length=words.next().unwrap() as usize;
        assert_eq!(keys[0] as usize,length+1);
        let expected=words.by_ref().take(length).collect::<Vec<_>>();
        assert_eq!(&keys[1..1+length],expected);
        assert_eq!(sets,[words.next().unwrap(),words.next().unwrap()]);
        let refs=words.next().unwrap();
        let span=ffi::scene_referring(&keys,7).unwrap();
        let begin=span as u32 as usize;
        let end=(span>>32) as usize;
        assert_eq!(end-begin,3*refs as usize);
        for key in keys[begin..end].chunks_exact(3){
            assert_eq!(Some(key[1]),words.next());
        }
        let all=ffi::scene_references_end(&keys).unwrap();
        assert_eq!(all as usize,1+3*expected.chunks_exact(3).take_while(|k|k[0]>>56==0).count());
        steps+=1;
    }
    assert!(steps>0);
    println!("{steps} retained navigation updates matched");
}
