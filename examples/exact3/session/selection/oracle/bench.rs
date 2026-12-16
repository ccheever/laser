use std::hint::black_box;
use std::time::Instant;
mod k { include!("pick.rs"); }

fn main() {
    let rows=(0..256u64).map(|i|k::SesSelectEdit{
        point:k::SesSelection{turn:i/8,serial:i/2,identity:i as u32+1},digest:0,
    }).collect::<Vec<_>>();
    let sample=|linked:bool|{
        let now=Instant::now();
        let mut sum=0u64;
        for i in 0..65_536u64 {
            let id=black_box(i.wrapping_mul(193)%273);
            let at=(id/8,id/2);
            let n=if linked {
                k::ses_select_before(black_box(&rows),at.0,at.1).unwrap()
            }else{
                black_box(&rows).partition_point(|edit|(edit.point.turn,edit.point.serial)<at) as u32
            };
            sum+=u64::from(black_box(n));
        }
        (now.elapsed().as_nanos(),sum)
    };
    let control=sample(false).1;
    assert_eq!(sample(true).1,control);
    for i in 0..11{
        let (a,b)=if i%2==0{(sample(false),sample(true))}else{let b=sample(true);(sample(false),b)};
        let c=sample(false);
        assert_eq!((a.1,b.1,c.1),(control,control,control));
        println!("{},{},{},{},{}",a.0,b.0,c.0,std::mem::size_of_val(rows.as_slice()),control);
    }
}
