// Run directly on generated bindings, outside the crate tests and native
// return audit. Cancellation destroys the slot before any result can escape.
#[cfg(direction)]
include!(concat!(env!("TMPDIR"), "/te_direction/te_direction.rs"));
#[cfg(css)]
include!(concat!(env!("TMPDIR"), "/te_css/te_css.rs"));

fn vectors(bytes: &[u8], mut check: impl FnMut(&[u32], &[u8])) -> usize {
    let mut buf = bytes;
    let mut count = 0;
    while !buf.is_empty() {
        let n = u32::from_le_bytes(buf[..4].try_into().unwrap()) as usize;
        let data = &buf[4..4+n*4];
        let row: Vec<_> = data.chunks_exact(4)
            .map(|chunk|u32::from_le_bytes(chunk.try_into().unwrap())).collect();
        check(&row,data);
        count+=1;
        buf=&buf[data.len()+4..];
    }
    assert!(count>0);
    count
}

#[cfg(direction)]
fn main() {
    let mut job=host::Session::new(1).unwrap();
    let mut cancellations=0;
    let count=vectors(include_bytes!(concat!(env!("TMPDIR"),"/paragraph.bin")),|v,buf|{
        let at=68+4*v[8] as usize+20*v[9] as usize;
        let text=&buf[at..at+v[10] as usize];
        job.create(0).unwrap();
        assert!(job.start(0,text,text.len() as u64,v[0],v[1],v[2]!=0,v[3]!=0,true,v[4] as u8).unwrap());
        assert!(!job.start(0,text,text.len() as u64,0,255,false,false,false,0).unwrap());
        let mut info=[0;3];
        for _ in 0..v[5]{
            assert_eq!(job.poll(0,text).unwrap(),1);
            assert!(!job.summary(0,&mut info).unwrap());
            assert!(!job.read(0,0,&mut []).unwrap());
            assert!(!job.checkpoint(0,0,&mut [0;6]).unwrap());
            if cancellations<16{
                job.destroy(0).unwrap();
                cancellations+=1;
                assert!(job.summary(0,&mut info).is_err());
                job.create(0).unwrap();
                assert!(job.start(0,text,text.len() as u64,v[0],v[1],v[2]!=0,v[3]!=0,true,v[4] as u8).unwrap());
                assert_eq!(job.poll(0,text).unwrap(),1);
            }
        }
        assert_eq!(job.poll(0,text).unwrap(),0);
        assert_eq!(job.steps(0).unwrap(),v[6] as u8);
        assert!(job.summary(0,&mut info).unwrap());
        assert_eq!(info,v[7..10]);
        assert!(!job.summary(0,&mut [0;2]).unwrap());
        let mut dst=vec![0;v[8] as usize];
        assert!(job.read(0,0,&mut dst).unwrap());
        assert_eq!(dst,v[11..11+dst.len()]);
        assert!(!job.read(0,v[8],&mut [0]).unwrap());
        for i in 0..v[9] {
            let mut cp=[0;6];
            let pos=11+dst.len()+i as usize*5;
            assert!(job.checkpoint(0,i,&mut cp).unwrap());
            assert_eq!(cp[5],0);
            assert_eq!(cp[..5],v[pos..pos+5]);
        }
        assert!(!job.checkpoint(0,v[9],&mut [0;6]).unwrap());
        job.destroy(0).unwrap();
    });
    job.create(0).unwrap();
    assert!(job.start(0,b"\xff",1,0,255,false,false,false,0).unwrap());
    assert_eq!(job.poll(0,b"\xff").unwrap(),-1);
    assert!(!job.summary(0,&mut [0;3]).unwrap());
    job.destroy(0).unwrap();
    for base in [2,254,256] {
        for (input,expected) in [("abc",0),("א",-4),("a\u{301}",-4)] {
            job.create(0).unwrap();
            assert!(!job.start(0,b"",0,257,255,true,false,false,0).unwrap());
            assert!(!job.start(0,b"",0,255,0,true,false,false,0).unwrap());
            assert!(job.start(0,input.as_bytes(),input.len() as u64,base,255,true,false,false,0).unwrap());
            assert_eq!(job.poll(0,input.as_bytes()).unwrap(),expected);
            assert_eq!(job.summary(0,&mut [0;3]).unwrap(),expected==0);
            job.destroy(0).unwrap();
        }
    }
    job.create(0).unwrap();
    assert!(!job.line_begin(0,u32::MAX,1,0,0,0).unwrap());
    assert!(job.line_begin(0,u32::MAX-1,1,0,u32::MAX,0).unwrap());
    assert_eq!(job.index(0,false).unwrap(),u32::MAX-1);
    assert_eq!(job.step(0,u32::MAX,u32::MAX).unwrap(),4);
    assert!(!job.policy(0,1,0).unwrap());
    job.destroy(0).unwrap();
    let visual=vectors(include_bytes!(concat!(env!("TMPDIR"),"/visual.bin")),|v,_|{
        job.create(0).unwrap();
        assert!(job.line_begin(0,v[0],v[1],v[2],v[3],v[4]).unwrap());
        assert!(!job.line_begin(0,0,0,0,0,0).unwrap());
        if v[5]!=0 {assert!(job.policy(0,0,v[6]).unwrap());}
        assert!(job.policy(0,1,v[7]).unwrap());
        assert!(job.policy(0,2,v[8]).unwrap());
        assert!(!job.policy(0,3,0).unwrap());
        assert!(!job.policy(0,0,2).unwrap());
        assert!(!job.policy(0,2,2).unwrap());
        assert_eq!(job.ordered(0).unwrap(),u32::MAX);
        assert!(!job.copy_line(0,&mut [],&mut []).unwrap());
        for step in 0..v[9]{
            loop {
                let i=job.index(0,false).unwrap();
                let (cls,l)=if i==u32::MAX {(u32::MAX,u32::MAX)}else{
                    let p=12+(i-v[0]) as usize*3;
                    (v[p],v[p+1])
                };
                let code=job.step(0,cls,l).unwrap();
                if code==2 {continue}
                assert!(code<4);
                assert_eq!(code==0,step+1==v[9]);
                break
            }
        }
        assert_eq!(job.reads(0).unwrap(),v[10]);
        assert_eq!(job.ordered(0).unwrap(),v[11]);
        let mut levels=vec![0;v[1] as usize];
        let mut order=vec![0;v[11] as usize];
        assert!(job.copy_line(0,&mut levels,&mut order).unwrap());
        for (k,l) in levels.iter().enumerate(){assert_eq!(*l,v[14+k*3]);}
        assert_eq!(order,v[12+levels.len()*3..]);
        job.destroy(0).unwrap();
    });
    println!("{count} {visual} {cancellations}");
}

#[cfg(css)]
fn main(){
    let mut job=host::Session::new(1).unwrap();
    let mut cancellations=0;
    let seed=[u32::MAX,u32::MAX,63];
    let count=vectors(include_bytes!(concat!(env!("TMPDIR"),"/tailor.bin")),|v,buf|{
        let nw=v[8] as usize;
        let nc=v[9] as usize;
        let at=13+nw+nc+v[10] as usize*8;
        let text=&buf[at*4..at*4+v[11] as usize];
        // Advance each reader independently in very small UTF-8 loans.
        let s=std::str::from_utf8(text).unwrap();
        let part=|p:usize| &text[p..s.floor_char_boundary((p+4).min(text.len()))];
        let mut offsets=[0;2];
        let mut row=[0;9];
        let policy=[v[0],v[1],v[2],v[3],0];
        let len=text.len() as u64;
        job.create(0).unwrap();
        assert_eq!(job.stream(0,len,&[],&[],&policy,&mut offsets,&mut row).unwrap(),2);
        for &word in &v[13..13+nw]{assert_eq!(job.word(0,0,word.into()).unwrap(),0);}
        let mut seen=0;
        loop {
            let [a,b]=offsets;
            match job.stream(0,len,part(a as usize),part(b as usize),&policy,&mut offsets,&mut row).unwrap(){
                0=>break,
                1=>{
                    let p=13+nw+nc+8*seen;
                    assert_eq!(row[8],0);
                    assert_eq!(row[..8],v[p..p+8],"{s:?}");
                    seen+=1;
                }
                2=>assert_ne!(offsets,[a,b]),
                _=>panic!("valid stream refused"),
            }
        }
        assert_eq!(seen,v[10] as usize);
        job.destroy(0).unwrap();
        for cancel in [true,false]{
            if cancel && (v[5]==0 || cancellations==16){continue}
            job.create(0).unwrap();
            assert!(job.begin(0,0,v[11],v[7],true,v[4] as u8,&seed).unwrap());
            assert!(!job.begin(0,0,v[11],v[7],true,v[4] as u8,&seed).unwrap());
            assert!(job.text(0,text,&[v[0],v[1],v[2],v[3],0]).unwrap());
            // A direct text loan has an identity map and no projected Flow.
            assert_eq!(job.original(0,0).unwrap(),0);
            for &word in &v[13..13+nw]{assert_eq!(job.word(0,0,word.into()).unwrap(),0);}
            for &c in &v[13+nw..13+nw+nc]{assert!(job.cluster(0,c).unwrap());}
            for _ in 0..v[5]{
                assert_eq!(job.poll(0).unwrap(),1);
                assert_eq!(job.count(0).unwrap(),-1);
                assert!(!job.read(0,0,&mut [0;8]).unwrap());
                if cancel {break}
            }
            if cancel{
                job.destroy(0).unwrap();
                cancellations+=1;
                assert!(job.count(0).is_err());
                continue
            }
            assert_eq!(job.poll(0).unwrap(),0);
            assert_eq!(job.count(0).unwrap(),v[10] as i64);
            assert_eq!(job.steps(0).unwrap(),v[6] as u8);
            for i in 0..v[10]{
                let mut row=[0;8];
                let p=13+nw+nc+8*i as usize;
                assert!(job.read(0,i,&mut row).unwrap());
                assert_eq!(row,v[p..p+8]);
            }
            assert!(!job.read(0,v[10],&mut [0;8]).unwrap());
            job.destroy(0).unwrap();
        }
    });
    job.create(0).unwrap();
    assert_eq!(job.word(0,0,0).unwrap(),-1);
    assert_eq!(job.poll(0).unwrap(),-3);
    assert!(!job.seal(0).unwrap());
    assert!(!job.begin(0,64,0,1,false,0,&seed).unwrap());
    assert!(!job.begin(0,0,0,0,false,0,&seed).unwrap());
    assert!(job.begin(0,1,3,1,false,0,&seed).unwrap());
    assert_eq!(job.word(0,0,0).unwrap(),-1);
    assert_eq!(job.poll(0).unwrap(),-3);
    assert!(!job.seal(0).unwrap());
    assert_eq!(job.add(0,&[0;12]).unwrap(),-1);
    assert_eq!(job.add(0,&[0,4,0xe01,0,0,0,0,0,0,9,3,6,0]).unwrap(),-1);
    assert_eq!(job.add(0,&[0,3,0xe01,0,0,0,0,0,0,9,6,3,0]).unwrap(),-1);
    assert_eq!(job.add(0,&[0,3,0xe01,0,0,0,0,0,0,9,3,6,0]).unwrap(),1);
    assert!(job.seal(0).unwrap());
    let mut meta=[0;2];
    let mut out=[0;3];
    assert!(!job.projection(0,&mut out[..2],&mut meta).unwrap());
    assert!(!job.projection(0,&mut out,&mut meta[..1]).unwrap());
    assert!(job.projection(0,&mut out,&mut meta).unwrap());
    assert_eq!(&out,"ก".as_bytes());
    assert_eq!(meta,[3,1]);
    let mut req=[0;4];
    assert_eq!(job.language(0,&mut req).unwrap(),2);
    assert_eq!(req,[0,3,9,1]);
    assert_eq!(job.word(0,2,1).unwrap(),-1);
    assert!(!job.reply(0,0,true).unwrap());
    assert_eq!(job.word(0,1,3).unwrap(),0);
    assert!(!job.reply(0,1,false).unwrap());
    assert!(job.reply(0,1,true).unwrap());
    assert!(!job.reply(0,1,true).unwrap());
    assert_eq!(job.original(0,3).unwrap(),3);
    assert!(!job.segment(0,0,&mut [0]).unwrap());
    assert_eq!(job.language(0,&mut req).unwrap(),0);
    assert!(!job.cluster(0,4).unwrap());
    assert!(job.cluster(0,3).unwrap());
    assert_eq!(job.poll(0).unwrap(),0);
    let mut dst=[0];
    assert!(!job.segment(0,1,&mut dst).unwrap());
    assert!(!job.segment(0,0,&mut []).unwrap());
    assert!(job.segment(0,0,&mut dst).unwrap());
    assert_eq!(dst,[3]);
    assert_eq!(job.poll(0).unwrap(),-3);
    assert_eq!(job.word(0,0,3).unwrap(),-1);
    job.destroy(0).unwrap();
    job.create(0).unwrap();
    assert_eq!(job.restore(0).unwrap(),-3);
    assert!(job.begin(0,3,4,1,false,0,&seed).unwrap());
    assert_eq!(job.add(0,&[0,1,97,0,0,0,0,0,0,0,0,1,0]).unwrap(),1);
    assert_eq!(job.add(0,&[1,4,(8<<24)|0xfffc,0,0,0,0,0,0,0,1,4,0]).unwrap(),0);
    assert!(job.seal(0).unwrap());
    assert_eq!(job.original(0,0).unwrap(),0);
    assert_eq!(job.original(0,1).unwrap(),4);
    assert_eq!(job.language(0,&mut req).unwrap(),0);
    assert!(job.cluster(0,1).unwrap());
    assert_eq!(job.poll(0).unwrap(),0);
    assert_eq!(job.count(0).unwrap(),2);
    let mut b=[0;8];
    assert!(job.read(0,0,&mut b).unwrap());
    assert_eq!(b[..2],[1,0]);
    assert!(job.read(0,1,&mut b).unwrap());
    assert_eq!(b[..2],[4,3]);
    assert_eq!(job.restore(0).unwrap(),-3);
    println!("{count} {cancellations}");
}
