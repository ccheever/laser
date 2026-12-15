fn range_vectors(p:&Parts,host:&super::super::Fixture,seq:&[u8],size:usize,i:usize){
    use crate::space::{literal,case};
    let files=std::cell::RefCell::new(host.clone());
    let live=Rows::default();
    let frozen=Rows::default();
    for j in 0..6{
        let reverse=j%2!=0;
        let limit=[1,64,65,200,64,200][j];
        let stop=[0,0,0,0,2,17][j];
        host.advice.borrow_mut().clear();
        let mut keys=vec![];
        let range=Range{lo:Bound::Unbounded,hi:Bound::Unbounded,limit,reverse};
        p.range(&files,[&live,&frozen],range,&mut |k,v|{
            assert_eq!(k[0],v[0]);
            keys.push(k[0]);
            stop==0 || keys.len()<stop
        }).unwrap();
        let groups:Vec<_>=host.advice.borrow().iter().map(|n|*n as u8).collect();
        case("rascan",i*6+j);
        println!("\treturn sw_test_ra_scan(seq: {}, size: {size}, reverse: {reverse}, limit: {limit}, stop: {stop}, want: {}, advice: {})",literal(seq),literal(&keys),literal(&groups));
    }
    if i==2 {
        for j in 0..8 {
            let reverse=j&1!=0;
            let stop=j&2!=0;
            let bad=j/4;
            let at=4096+bad*(size+1);
            host.bytes.borrow_mut().get_mut(&10).unwrap()[at]^=1;
            let range=Range{lo:Bound::Unbounded,hi:Bound::Unbounded,limit:10,reverse};
            let mut keys=vec![];
            let result=p.range(&files,[&live,&frozen],range,&mut |k,_|{keys.push(k[0]);!stop});
            host.bytes.borrow_mut().get_mut(&10).unwrap()[at]^=1;
            case("raerror",j);
            println!("\treturn sw_test_ra_error(reverse: {reverse}, stop: {stop}, bad: {bad}, refused: {}, keys: {})",result.is_err(),literal(&keys));
        }
    }
}
