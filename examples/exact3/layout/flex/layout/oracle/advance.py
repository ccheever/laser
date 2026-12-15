from pathlib import Path
from geo import wrap
BASE=Path(__file__).resolve().parent
def change(body,old,new,expected=1):
    assert body.count(old)==expected,(old,body.count(old))
    return body.replace(old,new)

def trace(src):
    p=src/"layout.rs"
    body=p.read_text()
    body=wrap(body,"begin_cross",0,"let mut d=[0;168];self.lines[self.line].project_line(&mut d[64..]);","save_advance(32,&d,&[phase_tag(&self.phase),self.i as u32]);")
    body=change(body,"                    if let Some(l) = self.lines.last() {","                    let d=self.advance_input(parent,27);if let Some(l) = self.lines.last() {")
    body=change(body,"self.main = self.used_inner(a, content);\n                    self.phase = Phase::Line;","""self.main = self.used_inner(a, content);
                    self.phase = Phase::Line;
                    save_advance(27,&d,&[phase_tag(&self.phase),self.natural_main.raw() as u32,self.main.raw() as u32]);""")
    body=change(body,"                if self.line == self.lines.len() {\n                    self.cross =","""                let d=self.advance_input(parent,28);
                if self.line == self.lines.len() {
                    self.cross =""")
    body=change(body,"                    break;\n                }\n                let l = &self.lines[self.line];\n                let capacity", """                    save_advance(28,&d,&[phase_tag(&self.phase),self.cross.raw() as u32,self.i as u32,self.line as u32]);
                    break;
                }
                let l = &self.lines[self.line];
                let capacity""")
    body=change(body,"self.resolution = Some(resolution);","""self.resolution = Some(resolution);
                let mut r=[0,0,self.i as u32,self.line as u32,self.fast as u32,growing as u32,0,0,l.end as u32,1];
                write_long(&mut r,6,capacity);""")
    for name in ["Minimum","Resolve"]:
        needle=f"self.phase = Phase::{name};"
        body=change(body,needle,needle+"r[0]=phase_tag(&self.phase);save_advance(28,&d,&r);")
    body=change(body,"                    let l = &mut self.lines[self.line];\n                    if self.i == l.end {","""                    let mut d=self.advance_input(parent,29);
                    let l = &mut self.lines[self.line];
                    if self.i == l.end {""")
    body=change(body,"self.line += 1;\n                        self.phase = Phase::Line;","""self.line += 1;
                        self.phase = Phase::Line;
                        let mut r=[phase_tag(&self.phase),l.cross.raw() as u32,self.line as u32,0,0];
                        write_long(&mut r,3,self.cross_sum);save_advance(29,&d,&r);""")
    body=change(body,"let matches = if a == 0 {","let matches = if a == 0 {",2)
    left=body.index("                    if skip_cross {")
    right=body.index("        // 4. Pack",left)
    cross=body[left:right]
    cross=change(cross,"let matches = if a == 0 {","save_advance(29,&d,&[101,a as u32,target.raw() as u32]);let matches = if a == 0 {",2)
    cross=change(cross,"if !matches {","d[164]=matches as u32;if !matches {")
    cross=change(cross,"if matches {","d[164]=matches as u32;if matches {save_advance(29,&d,&[102]);")
    cross=change(cross,"self.i += 1;\n                        continue;","""self.i += 1;
                        let mut r=[phase_tag(&self.phase),self.i as u32,0,0,0,(d[163]!=0&&self.items[self.i-1].final_id.is_none()) as u32];
                        write_long(&mut r,2,self.lines[self.line].main_used);
                        save_advance(29,&d,&r);
                        continue;""")
    cross=change(cross,"finish_return!(self.ask_cross(ctx, parent));","save_advance(29,&d,&[103,0,0,0,0,(d[163]!=0&&self.items[self.i].final_id.is_none()) as u32]);finish_return!(self.ask_cross(ctx, parent));",2)
    body=body[:left]+cross+body[right:]
    left=body.index("                    let (end, line_cross)")
    right=body.index("        // 5. Trailing",left)
    place=body[left:right]
    place=change(place,"let (end, line_cross)","let mut d=self.advance_input(parent,30);let (end, line_cross)")
    place=change(place,"                        break;","""                        save_advance(30,&d,&[phase_tag(&self.phase),self.line as u32,self.i as u32]);
                        break;""")
    place=change(place,"                            if b == 0 {","                            save_advance(30,&d,&[101,b as u32,target.raw() as u32]);if b == 0 {")
    place=change(place,"                        if !keep {","                        if d[163]!=0{d[164]=keep as u32;}if !keep {")
    place=change(place,"if let Some(id) = self.take_final(self.i) {","if let Some(id) = self.take_final(self.i) {save_advance(30,&d,&[102]);")
    place=change(place,"finish_return!(self.ask_place(ctx, parent, line_cross));","save_advance(30,&d,&[103,0,0,0,0,d[163]]);finish_return!(self.ask_place(ctx, parent, line_cross));")
    body=body[:left]+place+body[right:]
    body=change(body,"self.independent &= self.placed.len()","let mut d=self.advance_input(parent,31);d[166]=self.placed.len() as u32;d[167]=ctx.tree.children(ctx.node).len() as u32;self.independent &= self.placed.len()")
    body=change(body,"finish_return!(self.finish_fragment(ctx, parent));","save_advance(31,&d,&[self.independent as u32]);finish_return!(self.finish_fragment(ctx, parent));")
    p.write_text(body+"\n"+(BASE/"adapter/advance_wire.rs").read_text()+"""
fn save_advance(op:u64,d:&[u32],q:&[u32]){
 if !cfg!(target_arch="wasm32"){
 let mut row=vec![op,d.len() as u64,10];
 row.extend(d.iter().chain(q).map(|&x|x as u64));
 row.resize(3+d.len()+10,0);
 crate::trace::save(&row);
 }
}
""")

def adapt(src,replace):
    p=src/"layout.rs"
    body=p.read_text()
    body=replace(body,"begin_cross","""
let mut d=[0;168];self.lines[self.line].project_line(&mut d[64..]);
let q=advance(32,&d);
self.phase=next_phase(q[0]);self.i=q[1] as usize;""")
    i=body.index("                    if let Some(l) = self.lines.last() {")
    j=body.index("                    break;",i)
    body=body[:i]+"""
let q=advance(27,&self.advance_input(parent,27));
self.phase=next_phase(q[0]);
self.natural_main=u(q[1]);self.main=u(q[2]);
"""+body[j:]
    i=body.index("                if self.line == self.lines.len() {\n                    self.cross =")
    j=body.index("                    if let Some(step) = self.step_cold_loop",i)
    body=body[:i]+"""
let q=advance(28,&self.advance_input(parent,28));
self.phase=next_phase(q[0]);
self.line=q[3] as usize;self.i=q[2] as usize;
if q[9]==0{self.cross=u(q[1]);break;}
self.fast=q[4]!=0;
let capacity=read_long(&q,6);
let resolution=match q[4]{
 1=>Lengths::Stack(Stack::new(capacity,&self.lines[self.line].bases,&self.targets[self.i..q[8] as usize])),
 0=>Lengths::General(Resolution::new(capacity,q[5]!=0)),
 _=>unreachable!()
};
#[cfg(debug_assertions)]
if let Some(counts)=budget.flex_paths.as_mut().filter(|c|c.node==ctx.node){
 match resolution{Lengths::Stack(_)=>counts.stack+=1,Lengths::General(_)=>counts.general+=1}
}
self.resolution=Some(resolution);
if matches!(self.phase,Phase::Minimum){
"""+body[j:]
    body=change(body,"                self.phase = Phase::Resolve;","")
    i=body.index("                let skip_cross =")
    j=body.index("        // 4. Pack",i)
    body=body[:i]+"""
loop{
 charge!();
 let q=self.lookup(29,parent,ctx);
 match q[0]{
 8=>{
    self.phase=next_phase(q[0]);self.lines[self.line].cross=u(q[1]);
    self.line=q[2] as usize;self.cross_sum=read_long(&q,3);break;
 },
 13=>{self.i=q[1] as usize;self.lines[self.line].main_used=read_long(&q,2);},
 102=>{
    let id=self.items[self.i].final_id.unwrap();
    self.collect_cross(ctx,id,false,#[cfg(debug_assertions)] budget);
 },
 103=>finish_return!(self.ask_cross(ctx,parent)),
 _=>unreachable!()
 }
}
}
}
"""+body[j:]
    i=body.index("                    let (end, line_cross)")
    j=body.index("                        if let Err(error) = self.place(ctx, parent, id, true)",i)
    body=body[:i]+"""
let q=self.lookup(30,parent,ctx);
if q[0]==102{
 let id=self.take_final(self.i).unwrap();
"""+body[j:]
    body=change(body,"""                    } else {
                        finish_return!(self.ask_place(ctx, parent, line_cross));
                    }""","""                    }else if q[0]==103{
 let line_cross=self.lines[self.line].cross;
 finish_return!(self.ask_place(ctx,parent,line_cross));
}else{
 self.phase=next_phase(q[0]);self.line=q[1] as usize;self.i=q[2] as usize;break;
}""")
    i=body.index("            self.independent &= self.placed.len()")
    j=body.index("            finish_return!(self.finish_fragment",i)
    body=body[:i]+"""
let mut d=self.advance_input(parent,31);
d[166]=self.placed.len() as u32;d[167]=ctx.tree.children(ctx.node).len() as u32;
self.independent=advance(31,&d)[0]!=0;
"""+body[j:]
    p.write_text(body+"\n"+(BASE/"adapter/advance_wire.rs").read_text()+"\n"+(BASE/"adapter/advance_adapter.rs").read_text())
