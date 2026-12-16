#[derive(Copy,Clone)]
struct CapturedInputs;
// PREFIX
fn main() {
    for i in 0..64 {
        let resident=(i&1!=0).then_some(());
        let selected_inputs=(i&2!=0).then_some(CapturedInputs);
        let companion=i&4!=0;
        let text_styles=i&8!=0;
        let scroll=i&16!=0;
        let reports=i&32!=0;
        // CREATE
        println!("create\t{i}\t{create}");
        if i<32 {
            let origin=(i&4!=0).then_some(());
            let worker_engine=i&16!=0;
            create="dialog_create".into();
            let mut header=String::new();
            // HEADER
            println!("header\t{i}\t={}",header.replace('\n',"\\n"));
        }
    }
    for n in 0..=35 {
        let enabled=n!=33;
        let selected_inputs=(n!=34).then_some(());
        let excludes=(0..33).map(|i|n==i).collect::<Vec<_>>();
        let worker=enabled /* WORKER */;
        println!("worker\t{n}\t{worker}");
    }
}
