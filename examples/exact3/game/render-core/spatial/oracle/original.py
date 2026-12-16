"""Expose private queue operations from the pin without rewriting their bodies."""


def prepare(work, src):
    text = (src / 'spatial.rs').read_text()
    pending = text[text.index('#[derive(Default)]\nstruct Pending'):text.index('pub(crate) struct Spatial')]
    methods = text[text.index('    pub fn queue('):text.index('    pub fn evaluate(')]
    with (work / 'original.rs').open('a') as out:
        out.write(pending + '''
#[derive(Default)]
struct Spatial {
    pending: Vec<Pending>,
    changed: Vec<u32>,
    settle: [Vec<u32>; 2],
}
impl Spatial {
''' + methods + '}\n')
