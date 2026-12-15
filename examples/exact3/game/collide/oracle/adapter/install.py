dependent='exact-game-rigid-source'
p=src/'source.rs'
t=p.read_text()
for method,code in [
    ('cell','Part(port_ffi::co_part_cell(x as u32,y as u32).unwrap())'),
    ('index','Part(port_ffi::co_part_index(i).unwrap())'),
    ('as_cell','let xy=port_ffi::co_part_as_cell(self.0).unwrap(); [(xy>>32) as i32,xy as i32]'),
    ('as_index','port_ffi::co_part_as_index(self.0).unwrap()'),
    ('bits','port_ffi::co_part_bits(self.0).unwrap()')]:
    t=body(t,'pub fn '+method+'(',code)
p.write_text(t)
