"""Run the live adapter's child-index conversion under independent rustc settings."""
from work import *

def overflow():
    src=Path('oracle/adapter/children.rs').read_text()
    helper=src[src.index('fn child_range('):]
    (OUT/'overflow.rs').write_text('use observe_k as k;\n'+helper+'''
fn main() {
    for i in [0, u32::MAX as usize, 1usize<<32, usize::MAX-1, usize::MAX] {
        let mut rust=(3,4);
        let mut adapted=rust;
        let stock=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||rust=(i,i+1)));
        let tested=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||adapted=child_range(i)));
        assert_eq!((tested.is_ok(),adapted),(stock.is_ok(),rust));
        if i==usize::MAX {println!("{}",if stock.is_err() {"panic"} else {"wrap"});}
    }
}
''')
    results={}
    for checked in ('yes','no'):
        for debug in ('yes','no'):
            opts=[f'-Coverflow-checks={checked}',f'-Cdebug-assertions={debug}']
            run('rustc','--edition=2024','--extern',f'observe_k={OUT}/libobserve_k.rlib',
                *opts,'overflow.rs','-o','overflow')
            actual=run(OUT/'overflow').strip().splitlines()[-1]
            assert actual==('panic' if checked=='yes' else 'wrap')
            results[' '.join(opts)]=actual
    return results
if __name__=='__main__':print(overflow())
