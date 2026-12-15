use exact_game_data::{Field, LoadReport, Shape};

fn main() {
    for n in [0u32,1,7,256,2048] {
        let fields:Vec<_>=(0..n).map(|tag|Field{tag,name:"",shape:Shape::U8,default:None}).collect();
        for scan in [false,true] {
            let mut report=LoadReport::default();
            let work=if scan {
                fields.iter().map(|f|report.field_counted(17,f.tag,false,false,true)).sum()
            } else {
                report.removed_fields(17,&fields)
            };
            assert_eq!(report.fields.len(),n as usize);
            for (i,f) in report.fields.iter().enumerate() {
                assert_eq!((f.id,f.tag,f.changed,f.defaulted,f.removed),(17,u32::try_from(i).unwrap(),0,0,1));
            }
            println!("{n} {scan} {work}");
        }
    }
}
