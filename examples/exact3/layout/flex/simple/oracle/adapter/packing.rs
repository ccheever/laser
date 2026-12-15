let used_cross=i_used(m,b,cross_sum)?;
let mut inner=[ZERO;2];inner[a]=used_main;inner[b]=used_cross;
let num_lines=lines.as_slice().len();
let mut cursor=0;
for (li,line) in lines.as_mut_slice().iter_mut().enumerate(){
    let q=i_run(&i_pack_pass(m,line,used_cross,cursor,cross_sum,s,li,num_lines,single_line));
    line.cross=u(q[0]);line.offset=i_read(&q[1..]);cursor=i_read(&q[3..]);
}
