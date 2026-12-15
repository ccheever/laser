#[cfg(exact_core_no_std)]
use crate::no_std_prelude::*;
use exact_layout::*;

pub fn configure_button_content(style:&mut BoxStyle)->Result<(),&'static str>{
    let d=button_call(&config_row(style));
    if d[0]==0{return Err("button-content-layout")}
    if d[1]!=0{style.align_content=AlignContent::Center}
    if d[2]==4{style.leaf_sizing=LeafSizing::Button}
    Ok(())
}
pub fn button_fits(style:&BoxStyle,parent:Option<Display>)->bool{button_call(&fit_row(style,parent))[0]!=0}

type MakeFrame=Box<dyn Fn(&QuestionKind)->Result<Box<dyn SolverFrame>,LayoutRefusal>>;
struct Refused(LayoutRefusal);
impl SolverFrame for Refused{
    fn step(&mut self,_:&mut StepContext<'_>,_:&mut Budget)->FrameStep{FrameStep::Refuse(self.0.clone())}
}
fn build(make:&MakeFrame,k:&QuestionKind)->Box<dyn SolverFrame>{
    let a=make(k);
    match button_call(&[6,a.is_ok() as u32])[0]{
        1=>a.ok().unwrap(),_=>Box::new(Refused(a.err().unwrap()))
    }
}
enum Pass{Measure(Available),Final}
pub struct ButtonFrame{
    inner:Box<dyn SolverFrame>,kind:QuestionKind,make:MakeFrame,pass:Pass,
    widths:Vec<LayoutUnit>,checked:bool,allow_clamped_labels:bool
}
fn probing(k:&QuestionKind,v:Available)->QuestionKind{
    let mut s=*ct_space(k).unwrap();
    s.available[0]=v;QuestionKind::Layout(s)
}
impl ButtonFrame{
    pub fn new(kind:&QuestionKind,fits:bool,make:impl Fn(&QuestionKind)->Result<Box<dyn SolverFrame>,LayoutRefusal>+'static)->Self{
        let make:MakeFrame=Box::new(make);
        let (pass,k)=match button_call(&first_row(kind,fits))[0]{
            1=>(Pass::Measure(Available::MaxContent),probing(kind,Available::MaxContent)),
            _=>(Pass::Final,kind.clone())
        };
        Self{inner:build(&make,&k),kind:kind.clone(),make,pass,widths:Vec::new(),checked:false,allow_clamped_labels:false}
    }
    pub fn with_clamped_labels(mut self)->Self{self.allow_clamped_labels=button_call(&[6,0,1])[1]!=0;self}
    fn fitted(&self)->QuestionKind{
        let d=button_call(&fitted_row(&self.kind,&self.widths));
        let mut k=self.kind.clone();
        if d[0]!=0{
            let (QuestionKind::Layout(s)|QuestionKind::Measure(s))=&mut k else{unreachable!()};
            s.fixed[0]=Some((ct_unit(d[1]),Definite(true)));
        }
        k
    }
}
impl SolverFrame for ButtonFrame{
    fn step(&mut self,ctx:&mut StepContext<'_>,budget:&mut Budget)->FrameStep{
        let scope=match button_call(&[5,self.checked as u32,self.allow_clamped_labels as u32])[0]{
            1=>crate::check_button_contents(ctx.tree,ctx.node),
            2=>crate::button_scope::check_button_contents_with_clamped_labels(ctx.tree,ctx.node),
            _=>Ok(())
        };
        if let Err(e)=scope{return FrameStep::Refuse(e)}
        self.checked=true;
        let answer=self.inner.step(ctx,budget);
        let FrameStep::Finish(FrameAnswer::Layout(id))=answer else{return answer};
        let f=ctx.arena.get(id);
        let d=button_call(&button_row(&self.pass,&self.kind,&f));
        match d[0]{
            0=>answer,
            1|2=>{
                let width=f.size.width;drop(f);ctx.arena.release(id);self.widths.push(width);
                let (pass,k)=if d[0]==1{(Pass::Measure(Available::MinContent),probing(&self.kind,Available::MinContent))}
                    else{(Pass::Final,self.fitted())};
                self.pass=pass;self.inner=build(&self.make,&k);FrameStep::Continue
            }
            3=>{
                let mut copy=(*f).clone();drop(f);
                copy.baselines.last=Some(ct_unit(d[1]));
                let root=ctx.arena.insert(copy);ctx.arena.release(id);
                FrameStep::Finish(FrameAnswer::Layout(root))
            }
            _=>unreachable!()
        }
    }
}
