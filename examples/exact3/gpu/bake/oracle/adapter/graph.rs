fn graph(module: &naga::Module, entry: &naga::Function) -> (Vec<u32>, Vec<u32>) {
    use naga::{Expression as E, Statement as S};
    fn calls(b: &naga::Block, words: &mut Vec<u32>) {
        for stmt in b.iter() {
            match stmt {
                S::Block(b) => calls(b, words),
                S::If { accept, reject, .. } => {
                    calls(accept, words);
                    calls(reject, words);
                }
                S::Loop {
                    body, continuing, ..
                } => {
                    calls(body, words);
                    calls(continuing, words);
                }
                S::Switch { cases, .. } => {
                    for c in cases {
                        calls(&c.body, words)
                    }
                }
                S::Call {
                    function,
                    arguments,
                    ..
                } => {
                    words.extend([function.index() as u32, arguments.len() as u32]);
                    words.extend(arguments.iter().map(|a| a.index() as u32));
                }
                _ => (),
            }
        }
    }
    let mut offsets = vec![0];
    let mut words = Vec::new();
    for f in module.functions.iter().map(|(_, f)| f).chain([entry]) {
        words.extend([f.arguments.len() as u32, f.expressions.len() as u32]);
        for (_, e) in f.expressions.iter() {
            words.extend(match *e {
                E::GlobalVariable(g) => [1, g.index() as u32],
                E::FunctionArgument(i) => [2, i],
                E::Load { pointer } => [3, pointer.index() as u32],
                E::ImageSample { image, .. } => [4, image.index() as u32],
                _ => [0, 0],
            });
        }
        calls(&f.body, &mut words);
        offsets.push(words.len().try_into().unwrap());
    }
    (offsets, words)
}
