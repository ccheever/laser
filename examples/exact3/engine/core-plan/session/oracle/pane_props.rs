use exact_core::{CoreFault,SlotId,style_ir::{StyleValue,StyleOperand}};
const PANE_PROPS:[usize;8]=[0,1,2,3,4,5,6,7];
struct Pane {props:[Option<StyleOperand>;8],next:[Option<StyleValue>;8]}
impl Pane {fn overrides(&self)->[Option<StyleValue>;8]{self.next}}
struct Turn {live:[Option<StyleOperand>;8],stop:u32,visited:u32}
impl Turn {
    fn inline_style_value(&self,_:SlotId,prop:usize)->Option<StyleOperand>{self.live[prop]}
    fn set_style_value(&mut self,_:SlotId,prop:usize,value:Option<StyleOperand>)->Result<(),CoreFault>{
        self.visited|=1<<prop;
        if self.visited.count_ones()>self.stop{return Err(CoreFault::InvalidPlan);}
        self.live[prop]=value;
        Ok(())
    }
}
include!("original_pane_props.rs");

fn packed(values:[Option<StyleOperand>;8])->u64{
    values.iter().enumerate().fold(0,|bits,(i,x)|{
        let n=match x {None=>0,Some(StyleOperand::Value(StyleValue::Length(v)))=>*v as u64,_=>unreachable!()};
        bits|(n<<(i*4))
    })
}
pub fn cases(){
    let detents=["","fit-content","fit-contentx","xfit-content","fit-content,medium","foo,fit-content,bar",
        "fit-content\u{a0}","\tfit-content\r","x\u{b}fit-content","é fit-content","fit-content\n","max\u{c}fit-content"];
    let sizes=[0,1,63,64,33554430,33554431,33554432,67108864,u32::MAX];
    let mut seed=0x46549a1ec3845fu64;
    let value=|id:u64|(id!=0).then_some(StyleValue::Length(id as i32));
    let operand=|id|value(id).map(StyleOperand::Value);
    for i in 0..192 {
        let mut draw=||{
            seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let n=seed>>60;
            if n>8 {0}else{n}
        };
        let mut row=[0;32];
        row.fill_with(&mut draw);
        let mut old=[None;8];
        let mut next=[None;8];
        let mut live=[None;8];
        let mut props=[None;8];
        for j in 0..8 {
            old[j]=value(row[j]);
            next[j]=value(row[8+j]);
            live[j]=operand(row[16+j]);
            props[j]=operand(row[24+j]);
        }
        let text=detents[i%detents.len()];
        let width=sizes[i%sizes.len()];
        let label=format!("pane_props_{}",i/16);
        for stop in 0..=8 {
            let mut pane=Pane{props,next};
            let mut turn=Turn{live,stop,visited:0};
            let result=pane.apply(&mut turn,SlotId::initial(1),old);
            super::record(&label,218,text,&row,&[width.into(),stop.into()],0,&[
                fit(text).into(),units(width) as u64,turn.visited.into(),result.is_err().into(),
                packed(pane.props),packed(turn.live)]);
        }
    }
}
