pub(super) fn all(p: &Plan) -> Vec<u8> {
    let mut codes = vec![];
    p.each_code(&mut |c| codes.push(c));
    let handlers = (0..p.handlers.len())
        .map(|i| HandlersId(u32::try_from(i).unwrap()))
        .collect::<Vec<_>>();
    super::wire::selected(p, 0, &codes, &handlers)
}
pub(super) fn pair(b: &mut Vec<u8>, name: &str, op: Opcode, c: &Constant) {
    b.push(
        FIELDS
            .iter()
            .position(|v| *v == name)
            .map_or(255, |i| u8::try_from(i).unwrap()),
    );
    b.push(op as u8);
    match c {
        Constant::Number(x) => {
            b.extend([0, 8, 0, 0, 0]);
            b.extend(x.to_le_bytes())
        }
        Constant::Bool(x) => b.extend([1, 1, 0, 0, 0, *x as u8]),
        Constant::Str(x) => {
            b.push(2);
            super::put(b, x)
        }
    }
}
pub(super) fn request(b: &[u8], arg: &[u8]) -> Vec<u8> {
    let mut s = (u32::try_from(b.len()).unwrap()).to_le_bytes().to_vec();
    s.extend(b);
    s.extend(arg);
    s
}
