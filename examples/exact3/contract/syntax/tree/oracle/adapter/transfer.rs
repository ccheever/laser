use crate::*;
include!("tree_codec.rs");
impl Wire for Span {
    fn write(&self, w: &mut Input) -> u64 {
        w.row(2, 0, &crate::tree_ast::fields(*self).map(u64::from))
    }
    fn read(d: &Output, id: u64) -> Self {
        let (_, cells) = d.row(id, 2);
        crate::tree_ast::span(std::array::from_fn(|i| u32::try_from(cells[i]).unwrap()))
    }
}
fn load(w: &Input) -> Output {
    let mut d = Output {
        rows: vec![0; w.nr as usize * 4],
        cells: vec![0; w.words.len()],
        ranges: vec![0; w.np as usize * 2],
        edges: vec![0; w.items.len()],
        bytes: vec![0; w.bytes.len()],
    };
    let mut lengths = [0; 5];
    assert!(
        tree_ffi::cs_tree_load(
            &w.ops,
            &w.words,
            &w.items,
            &w.bytes,
            &mut d.rows,
            &mut d.cells,
            &mut d.ranges,
            &mut vec![0; w.np as usize],
            &mut d.edges,
            &mut d.bytes,
            &mut lengths
        )
        .unwrap()
    );
    assert_eq!(
        lengths,
        [
            w.nr,
            u32::try_from(w.words.len()).unwrap(),
            w.np,
            u32::try_from(w.items.len()).unwrap(),
            u32::try_from(w.bytes.len()).unwrap()
        ]
    );
    d
}
pub(crate) fn publish(file: &mut File) {
    let mut w = Input::default();
    let routes = file.routes.write(&mut w);
    let profiles = file.color_profiles.write(&mut w);
    let theme = file.theme.write(&mut w);
    let design = file.design.write(&mut w);
    let packages = file.package_designs.write(&mut w);
    let modules = file.modules.write(&mut w);
    let d = load(&w);
    file.routes = Wire::read(&d, routes);
    file.color_profiles = Wire::read(&d, profiles);
    file.theme = Wire::read(&d, theme);
    file.design = Wire::read(&d, design);
    file.package_designs = Wire::read(&d, packages);
    file.modules = Wire::read(&d, modules);
}

#[cfg(test)]
pub(crate) fn check_parent_width(value: usize) -> usize {
    let mut w = Input::default();
    let id = value.write(&mut w);
    usize::read(&load(&w), id)
}
