// ABI-only admission and storage checks. No Rust AST can supply a broken row.
use crate::wc_ffi::{cl_warnings_counts as visit,cl_warnings_count_plan as plan};

fn row(t:&mut Vec<u8>, end:u32, parent:u32, index:u32, tag:u8, data:&[u8]){
    for word in [end,parent,0,u32::try_from(data.len()).unwrap(),index]{t.extend(word.to_le_bytes());}
    t.push(tag);
    t.extend(data);
}

pub fn check(){
    let mut bad=0;
    let mut reject=|t:&[u8]|{
        assert_eq!(plan(t,&mut [0;32]).unwrap(),u32::MAX);
        assert_eq!(visit(t,&mut [0;512]).unwrap(),u32::MAX);
        bad+=1;
    };
    for (tag,width) in [(53,16),(54,17),(56,8)]{
        for length in [width-1,width,width+1]{
            let end=42+length;
            let mut t=vec![];
            row(&mut t,end,0,0,0,&[]);
            row(&mut t,end,0,1,tag,&vec![0;length as usize]);
            if length!=width{reject(&t);continue}
            assert_eq!(plan(&t,&mut [0;2]).unwrap(),2);
            assert_eq!(visit(&t,&mut []).unwrap(),0);
            for offset in [0,21,25,33,37]{
                let mut changed=t.clone();
                changed[offset..offset+4].copy_from_slice(&u32::MAX.to_le_bytes());
                reject(&changed);
            }
            if tag==54{*t.last_mut().unwrap()=3;reject(&t);}
        }
    }
    // Nested arrows end together. Every frame is live at the innermost
    // identifier, then every frame must be popped before publication.
    let mut deepest=0;
    for depth in [0,1,2,127,128,16384u32]{
        let last=21*depth;
        let end=last+143;
        let mut t=vec![];
        row(&mut t,end,0,0,0,&[]);
        for i in 0..depth{row(&mut t,end,i*21,i+1,65,&[]);}
        row(&mut t,end,last,depth+1,53,&[0;16]);
        let mut hole=[0;17];hole[16]=1;
        row(&mut t,end-26,last+21,depth+2,54,&hole);
        row(&mut t,end-26,last+58,depth+3,70,&[]);
        row(&mut t,end,last+21,depth+4,22,b" cats");
        let mut expected=vec![1,0];
        for i in 1..=depth{expected.extend([65,i*21]);}
        expected.extend([54,last+58]);
        for _ in 0..depth{expected.extend([2,0]);}
        expected.extend([0,0]);
        let n=expected.len();
        let mut cmds=vec![0;n];
        assert_eq!(plan(&t,&mut cmds[..n-1]).unwrap(),u32::MAX-1);
        assert_eq!(plan(&t,&mut cmds).unwrap() as usize,n);
        assert_eq!(cmds,expected);
        deepest=deepest.max(depth);
        let mut msg=[0;512];
        let used=visit(&t,&mut msg).unwrap() as usize;
        assert!(used>12 && used<=msg.len());
        assert_eq!(visit(&t,&mut msg[..used-1]).unwrap(),u32::MAX-1);
    }
    eprintln!("Rejected {bad} malformed projections at both entry points. Depth {deepest} passed.");
}
