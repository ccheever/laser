// Record outside the measured suite. The order check never compares
// the number of instructions retired by different implementations.
thread_local! {
    static TICKETS:std::cell::RefCell<Vec<(usize,String)>>=Default::default();
    static POLLS:std::cell::RefCell<Vec<(usize,u8)>>=Default::default();
}
#[test]
fn compare_checkpoint_sequences(){
    use std::io::Write;
    let dir=std::env::var_os("BLOCK_CHECKPOINTS").unwrap();
    for tree in Tree::ALL {
        let stop=cancel(tree,Seed::None);
        TICKETS.with(|v|v.borrow_mut().clear());
        POLLS.with(|v|v.borrow_mut().clear());
        let (calls,second,polls)=read(tree,Seed::None,stop,Vec::new());
        let path=std::path::Path::new(&dir).join(tree.name());
        let mut out=std::io::BufWriter::new(std::fs::File::create(path).unwrap());
        writeln!(out,"{} {} {} {:?}",calls.len(),second,polls,stop).unwrap();
        let tickets=TICKETS.with(|v|std::mem::take(&mut *v.borrow_mut()));
        let mut tickets=tickets.into_iter().peekable();
        let steps=POLLS.with(|v|std::mem::take(&mut *v.borrow_mut()));
        let mut steps=steps.into_iter().peekable();
        for (i,(_,site,node)) in calls.iter().enumerate(){
            write!(out,"{site}").unwrap();
            if let Some(n)=node{write!(out," {} {}",n.index,n.generation).unwrap()}
            if steps.peek().is_some_and(|(k,_)|*k==i){
                write!(out," poll={}",steps.next().unwrap().1).unwrap()
            }
            if *site==Site::Reply{
                let (k,t)=tickets.next().unwrap();
                assert_eq!(k,i);
                write!(out," {t}").unwrap()
            }
            writeln!(out).unwrap();
        }
        assert!(steps.next().is_none()&&tickets.next().is_none());
        out.flush().unwrap();
    }
}
