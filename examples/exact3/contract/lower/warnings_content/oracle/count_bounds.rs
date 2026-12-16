// ABI-only admission and storage checks. No Rust AST can supply a broken row.
use crate::wc_ffi::{cl_warnings_counts as visit,cl_warnings_count_plan as plan};

fn row(t:&mut Vec<u8>, end:u32, parent:u32, index:u32, tag:u8, data:&[u8]){
    for word in [end,parent,0,u32::try_from(data.len()).unwrap(),index]{t.extend(word.to_le_bytes());}
    t.push(tag);
    t.extend(data);
}

pub fn check(){
    check_walk();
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

// Exercise the checked directory at the VM's slot boundary. The
// warning visitor can still traverse wider lexical frames.
fn check_walk(){
    use crate::wc_ffi::{cl_warnings_count_type as intern,cl_warnings_count_walk as walk};
    let mut types=[0;11];
    for (id,tag) in [12,3].into_iter().enumerate(){
        assert_eq!(intern(&mut types,&mut [],tag,0,0,&[]).unwrap() as usize,id);
    }
    let none=u32::MAX;
    for (depth,count) in [(1usize,3usize),(1,65536),(32769,0)]{
        let mut events=vec![];
        let mut pairs=vec![];
        for i in 0..depth{
            events.extend([65,0,none,pairs.len() as u32,2*count as u32]);
            for j in 0..count{pairs.extend([j as u32,none]);}
            assert_eq!(pairs.len(),(i+1)*count*2);
        }
        events.extend([54,0,if count>0{0}else{none},pairs.len() as u32,0]);
        for _ in 0..depth{events.extend([2,0,none,0,0]);}
        events.extend([0,0,none,0,0]);
        let mut scopes=vec![0;11+4*depth];
        let mut bindings=vec![0;2*pairs.len()];
        let root=[0,0,0,0,0,0,0,none,0,none,0];
        let mut ask=[0;3];
        let mut t=[0;38];t[20]=54;
        let limit=scopes.len()-1;
        assert_eq!(walk(&mut t,&[],&events,&types,&[],&root,&mut pairs,&mut scopes[..limit],&mut bindings,&mut [],&mut ask).unwrap(),none);
        assert_eq!(walk(&mut t,&[],&events,&types,&[],&root,&mut pairs,&mut scopes,&mut bindings,&mut [],&mut ask).unwrap(),depth as u32+1);
        assert_eq!(ask,[depth as u32+1,0,if count>0{0}else{none}]);
        let answer=[depth as u32,ask[0],0];
        assert_eq!(walk(&mut t,&[],&events,&types,&answer,&root,&mut pairs,&mut scopes,&mut bindings,&mut [0;8],&mut ask).unwrap(),none);
        assert_eq!(walk(&mut t,&[],&events,&types,&answer,&root,&mut pairs,&mut scopes,&mut bindings,&mut [0;9],&mut ask).unwrap(),0);
        assert_eq!(t[37],2);
    }
}
