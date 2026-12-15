from pathlib import Path
here=Path(__file__).resolve().parent
def read(name):return (here/(name+".rs")).read_text()
def wrap(s,name,before,after):
    i=s.index("{",s.index("fn "+name+"("))+1
    j=s.index("\n    }",i)
    return s[:i]+before+"let result=(||{"+s[i:j]+"})();"+after+"result"+s[j:]
def install(work,record,extra=False):
    path=work/"layout/block/src/content_alignment.rs"
    api=work/"layout/api/src/scroll.rs"
    s=path.read_text()
    t=api.read_text()
    if record:
        s=wrap(s,"new","","trace(row(&[0,style.align_content as u32]),&[result.divisor.unwrap_or(0) as u32,result.is_active() as u32]);")
        s=wrap(s,"is_active","","trace(row(&[5,self.divisor.unwrap_or(0) as u32]),&[result as u32]);")
        s=wrap(s,"begin","let input=row(&[1,self.divisor.unwrap_or(0) as u32,word(free)]);","trace(input,&[word(self.shift),result as u32]);")
        s=wrap(s,"step","let input=step_row(self,f);","observed(input,self,f,result);")
        s+=read("record")
        if extra:s+=read("extra")
        t=wrap(t,"finish","let input=lb_finish_row(&self,style,size,reverse);","""
            let mut reply=[0;16];
            if let Some(g)=&result{
                reply[0]=1;
                for (i,r) in [g.port,g.overflow].into_iter().enumerate(){
                    reply[1+4*i..5+4*i].copy_from_slice(&[r.x,r.y,r.width,r.height].map(|v|v.raw() as u32));
                }
            }
            lb_native::record_packet(&input,&reply);""")
        t=wrap(t,"shift_block","let mut input=lb_scroll_row(self,4);input[9]=shift.raw() as u32;","""
            let mut reply=[0;16];reply[..8].copy_from_slice(&lb_scroll_row(self,4)[1..9]);lb_native::record_packet(&input,&reply);""")
    else:
        s=s[:s.index("impl Alignment")]+read("adapter/alignment")+s[s.index("#[cfg(all(test, debug_assertions))]\nmod work_seed"):]
        i=t.index("    pub fn shift_block(")
        j=t.index("\n}",t.index("    pub fn finish(",i))
        t=t[:i]+read("adapter/scroll")+t[j:]
    path.write_text(s+read("adapter/pack"))
    api.write_text(t+read("adapter/scroll_pack"))
