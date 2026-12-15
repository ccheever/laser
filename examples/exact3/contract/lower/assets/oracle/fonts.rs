use super::{hex,words};
pub fn observe(){
    for name in ["A","A, B","\"A,B\", serif","'serif'","SYSTEM-UI, -apple-system","Arial Black","\u{a0}A\u{2002}, \u{3000}serif\u{2000}",
        "A,,B","'A","A\\ B","A\"B\"","'\"A\"'","A;","cursive","revert","1Sans","A, inherit",
        "𝄞, '🗾'", "A , \"B\" ,   C", &vec!["A";64].join(","),&vec!["B";65].join(",")]{
        let mut ends=vec![];
        let mut bytes=String::new();
        let status=match exact_forma::family_names(name){
            Ok(v)=>{for part in v{bytes.push_str(&part);ends.push(u32::try_from(bytes.len()).expect("asset offset exceeds u32"));}0},
            Err(e)=>{bytes=e.message;ends.push(u32::try_from(bytes.len()).expect("asset offset exceeds u32"));match e.id{"lower-font-family-wide"=>7,"lower-font-family-generic"=>6,_=>1}}
        };
        println!("family\t{}\t{}\t{}\t{}",hex(name.as_bytes()),status,hex(bytes.as_bytes()),words(&ends));
    }
    for data in [
        vec![(0,900,900,false,true),(0,100,100,false,true)],
        vec![(0,100,100,false,true),(0,900,900,false,false)],
        vec![(0,100,100,false,true),(0,800,900,false,true)],
        vec![(0,900,900,false,true),(0,100,100,false,true),(0,400,400,false,true)],
        vec![],vec![(0,100,100,false,true),(0,900,900,false,true)],
        vec![(0,100,100,false,true),(0,900,900,false,true),(1,500,500,false,false)],
        vec![(0,100,100,false,true),(0,700,700,false,true),(0,900,900,false,true),(1,500,500,false,false)],
        vec![(0,100,100,false,true),(0,900,900,true,true)],
        vec![(0,100,100,false,false),(0,900,900,false,false)],
        vec![(0,100,100,false,true),(0,900,900,false,true),(1,100,120,false,true)],
        vec![(0,100,100,false,true),(1,500,700,true,true),(0,900,900,false,true)]
    ]{
        let mut raw=vec![];
        let mut faces=vec![];
        let mut variable=vec![];
        for (key,low,high,italic,var) in data{
            raw.extend([key,key+1,u32::from(italic),low,high,1000,1000,u32::from(var),1]);
            faces.push(exact_plan::builder::Face{source:if key==0{"A"}else{"B"},weight:[u16::try_from(low).unwrap(),u16::try_from(high).unwrap()],stretch:[1000;2],italic});
            variable.push(var);
        }
        join_pinned_weights(&mut faces,&variable);
        let mut result=vec![];
        for face in faces{
            result.extend([u32::from(face.source=="B"),u32::from(face.weight[0]),u32::from(face.weight[1]),u32::from(face.italic)]);
        }
        println!("faces\t{}\t{}",words(&raw),words(&result));
    }
}
