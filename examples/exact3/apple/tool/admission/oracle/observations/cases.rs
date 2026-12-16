use serde_json::{json,Value};

fn check(scroll:bool, values:[u64;6], fixed:bool) {
    let [attempts,publications,paints,rows,reads,visits]=values;
    let row=json!({"work":{"attempts":attempts,"publications":publications,"scopePaints":paints,
                         "scopeRows":rows,"scopeReads":reads,"scopeVisits":visits}});
    // @original
    let expected=check_work(&row,scroll);
    let got=k::at_admission_scope_work(scroll,attempts,publications,paints,rows,reads,visits).unwrap();
    assert_eq!(got,expected,"scroll={scroll} {row}");
    if fixed { println!("{}",json!([scroll,values,expected])); }
}
fn main(){
    let mut seed=1811u64;
    for scroll in [false,true] {
        let n=if scroll {1} else {2};
        for i in 0..6 {
            for value in [0,1,2,3,4,5,6,7,1<<32,u64::MAX] {
                let mut a=[1,1,n,n,n,1];
                a[i]=value;
                check(scroll,a,true);
            }
        }
    }
    let mut compared=0;
    for _ in 0..limit() {
        let x=next(&mut seed);
        let scroll=x&16!=0;
        let n=if scroll {1} else {2};
        let mut a=[1,1,n,n,n,(x>>8)%9];
        if x>>63!=0 {
            a[(x as usize>>4)%6]=if x&4==0 {next(&mut seed)%9} else {next(&mut seed)};
        }
        check(scroll,a,false);
        compared+=1;
    }
    println!("compared {compared}");
}
