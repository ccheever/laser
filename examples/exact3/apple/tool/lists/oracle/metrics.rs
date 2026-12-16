fn metrics() {
    for n in [0,1,2,6,7,u64::MAX] {
        for present in [0,3,5,6,7] {
            let counts = [n, u64::from(n==2), u64::from(n!=7)];
            let mut moves = vec![];
            for (i,op) in ["enter","reenter","edit"].iter().enumerate() {
                if present & (1<<i) != 0 {
                    moves.push(json!({"operation":op, "calls":counts[i]}));
                }
            }
            let errors = count_failures(&json!({"moves":moves}));
            let mut mask=0;
            for e in &errors {
                mask |= match e.split(':').next().unwrap() {
                    "enter"=>1,"reenter"=>2,"edit"=>4,_=>panic!("{e}"),
                };
            }
            println!("{}",json!(["counts",counts,present,mask,errors]));
        }
    }
    let session=|s:&[u64]| {
        let rows:Vec<_>=s.chunks_exact(4).map(|x|
            json!({"compared":x[0],"calls":x[1],"entries":x[2],"bytes":x[3]})).collect();
        let errors=session_failures(&json!({"sessions":rows}));
        let mut mask=0;
        for e in &errors {
            mask|=if e.starts_with("expected positive"){1}
                else if e.starts_with("second session"){2}
                else {assert!(e.starts_with("expected both"));4};
        }
        println!("{}",json!(["sessions",s,mask,errors]));
    };
    session(&[]);
    for (entries,bytes) in [(1,1),(4096,1048576),(4097,1024),(1024,1048577),(0,1),(1,0)] {
        let row=[1,1,entries,bytes,1,0,entries,bytes];
        session(&row);
        if entries==1 && bytes==1 {
            for i in 0..8 {
                let mut pair=row;
                pair[i]^=1;
                session(&pair);
            }
            session(&[1,0,1,1,1,1,2,2]);
        }
    }
    let corpus=|x:&[u64]| {
        let row=json!({
            "corpus":{"cases":x[0],"differences":vec![1;x[1] as usize]},
            "dynamic":{"calls":&x[2..6],"differences":x[6],"metrics":&x[7..11]},
            "cache":{"language":&x[11..13],"alignment":&x[13..15],"differences":x[15],
                "fragmentCalls":x[16],"fragmentBytes":x[17],"environmentCalls":&x[18..20],
                "environmentEntries":&x[20..23],"environmentBytes":&x[23..26],
                "bytesBeforeWarning":x[26],"bytesAfterWarning":x[27],"callsAfterWarning":x[28]},
            "capacity":{"entryLimitedTable":[x[29],x[31]],"byteLimitedTable":[0,x[30]],
                "styles":[[x[32],x[34]],[x[33],x[35]]],"expectedStyles":[0,0]}
        });
        let mut errors=vec![];
        check_corpus("list",&row,&mut errors);
        let labels=["UIKit corpus","corpus differs","Dynamic Type","typesetting language","natural alignment",
            "changed environment","paragraph fragments","appearance or content","memory warning",
            "cache entries did not","metric table allocation","style cache entries"];
        let mut mask=0;
        for e in &errors {
            let bit=1<<labels.iter().position(|s| e.contains(s)).expect(e);
            assert!(mask<bit);
            mask|=bit;
        }
        println!("{}",json!(["corpus",x,mask,errors]));
    };
    let row=[2526,0,1,1,1,1,0,9,8,9,7,1,1,1,1,0,4,2048,0,1,2,2,1,100,100,1,42,0,1,4096,1040000,1048576,64,16,0,0];
    corpus(&row);
    for i in 0..36 {
        let mut x=row;
        x[i]+=1;
        corpus(&x);
    }
    for (i,n) in [(17,0),(17,1),(23,0),(25,0),(25,100),(25,99),(26,0),(30,1039999),(30,1048576),(30,1048577),(31,0)] {
        let mut x=row; x[i]=n; corpus(&x);
    }
    corpus(&[0;36]);
}

fn recycle() {
    for scene in [vec![],vec![42],vec![1,3,3,u64::MAX]] {
        for writes in [vec![],vec![42],vec![1,3],vec![3,7,1],vec![1,3,u64::MAX]] {
            for count in [0,scene.len(),scene.len()+1] {
                let row=json!({"work":{"parented":count},"sceneOrder":scene,"parentedIDs":writes});
                let error=parenting_failure(&row,2).unwrap();
                let result=error.as_deref().map_or(0,|e|{
                    if e.contains("exceeding"){1} else {
                        let id:u64=e.split_whitespace().nth(4).unwrap().parse().unwrap();
                        writes.iter().position(|&w|w==id).unwrap()+2
                    }
                });
                println!("{}",json!(["parent",count,scene,writes,result,error]));
            }
        }
    }
    let a=json!({"1":[1,2],"4":[],"7":[29]});
    for b in [a.clone(),json!({}),json!({"1":[2,1],"4":[3],"7":[29]}),
              json!({"0":[3],"1":[1,2],"4":[],"5":[8],"7":[29]}),json!({"1":[1],"4":[],"7":[28]})] {
        for (lhs,rhs) in [(&a,&b),(&b,&a)] {
            let ((l,r),errors)=compare_requests(lhs,rhs).unwrap();
            let diff:Vec<u32>=errors.iter().map(|e|e.split_whitespace().nth(1).unwrap().trim_end_matches(':').parse().unwrap()).collect();
            println!("{}",json!(["requests",lhs,rhs,l,r,diff,errors]));
        }
    }
}
