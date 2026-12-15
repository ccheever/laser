let mut input = vec![rows.len() as u32];
let base = out.len();
for (r, &row) in rows.iter().enumerate() {
    if row != table {
        out.push(Item {slot:row,area:whole(y,1),spans:(1,1),grid:0});
    }
    let cells = if row == table {children.to_vec()} else {self.dom_children_of(row)};
    for cell in cells.into_iter().filter(|&c| of(c,Part::Cell)) {
        let spans=self.cell_spans(cell);
        input.extend([r as u32,spans.0,spans.1]);
        out.push(Item {slot:cell,area:Area{row:y,columns:spans.0,..Area::default()},spans,grid:0});
    }
    y+=1;
}
let count=input.len()/3;
let mut result=vec![0;1+2*count];
let mut links=vec![0;1+count];
assert_eq!(cl_abi::cl_form_group(&input,&mut result,&mut links),Ok(0));
columns=columns.max(result[0]);
let mut placed=result[1..].chunks_exact(2);
for item in &mut out[base..] {
    if self.part_of(item.slot)==Some(Part::Cell) {
        let location=placed.next().unwrap();
        item.area.column=location[0];
        item.area.rows=location[1];
    }
}
assert!(placed.next().is_none());
