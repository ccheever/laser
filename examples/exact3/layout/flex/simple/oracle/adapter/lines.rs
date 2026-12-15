let q=i_run(&i_pass(10,m,Some(lines.last_mut()),Some(it),single_line as u32,0));
let line=SimpleLine::i_unpack(&q);
it.through=line.grow_total;
if q[19]!=0{lines.push(line);}else{*lines.last_mut()=line;}
n=line.end;
}
let used_main=i_used(m,a,lines.as_slice()[0].hyp_sum)?;
for line in lines.as_mut_slice(){
    let q=i_run(&i_pass(12,m,Some(line),None,used_main.raw() as u32,0));
    let rows=&mut items[line.start..line.end];
    match q[0]{
        1=>{
            let mut remaining=i_read(&q[1..]);
            for it in rows.iter_mut().rev(){
                let step=i_run(&i_pass(13,m,None,Some(it),0,remaining));
                it.target=u(step[0]);remaining=i_read(&step[1..]);
            }
        }
        2|3=>resolve_line_flex(rows,i_read(&q[1..]),q[0]==2,a)?,
        0=>(),
        _=>unreachable!()
    }
}
