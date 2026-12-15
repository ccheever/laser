from pathlib import Path
import os,shutil
a=Path('oracle/adapter')
dest=Path(os.environ['EC_WORK'])/'engine/cost/src'
src=Path(os.environ['RUST_TREE'])/'engine/cost/src'
original=(src/'lib.rs').read_text()
def between(start,end):
    return original[original.index(start):original.index(end,original.index(start))]
# Only boundary declarations, public constants, the test-only engine constructor
# and the original Rust test modules survive the overlay.
text=(a/'lib.rs').read_text()
text+=between('pub const BLOCKED','impl Sample {')
text+=between('pub const RATIO_NOISE','pub fn law')
text+=between('#[cfg(test)]\npub(crate) fn core_engine','pub fn same')
text+='\n#[cfg(test)] mod rows;\n'
(dest/'lib.rs').write_text(text)
for m in ['counter.rs','drive.rs']:
    shutil.copyfile(a/m,dest/m)
for m in ['rows.rs','resident.rs']:
    orig=(src/m).read_text()
    test=orig[orig.index('#[test]'):]
    if m=='rows.rs':
        test=test[:test.index('#[cfg(test)]')]
    (dest/m).write_text((a/m).read_text()+'\n'+test)
for p in src.glob('*tests.rs'):
    assert (dest/p.name).read_bytes()==p.read_bytes()
shutil.copyfile(a/'build.rs',dest.parent/'build.rs')
