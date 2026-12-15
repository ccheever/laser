from pathlib import Path
import re

def blend(gpu,run,cargo,record):
    # Observe both products before the fixture assertion, including the
    # rejected product in the test whose only effect is an expected panic.
    p=gpu/'wgpu/tests/fixtures/blend_constant.rs'
    old=p.read_text()
    anchor='for v in [p, q] {'
    assert old.count(anchor)==1
    p.write_text(old.replace(anchor,anchor+'''
        println!("PRODUCT wg_whole_step(bits: {})=={}",v.to_bits(),(v-v.round()).abs()<1e-3);'''))
    test=gpu/'wgpu/tests/blend_constant.rs'
    original=test.read_text()
    try:
        # The two live draw tests each call this same fixture once. Exercise
        # the arithmetic without creating a device, plus the original panic.
        test.write_text(original+'\n#[test] fn fixture_only(){fixture::expected();fixture::expected();}\n')
        result=run(*cargo,'--test','blend_constant','--','--exact','fixture_only',
                   'seeded_a_product_between_steps_is_refused_by_the_fixture',
                   '--test-threads=1','--nocapture',cwd=gpu)
        assert '2 passed' in result
    finally:
        test.write_text(original)
        p.write_text(old)
    products=re.findall(r'PRODUCT (.+)',result)
    rows=sorted(set(products))
    assert any(row.endswith('false') for row in products) and any(row.endswith('true') for row in products)
    path=Path('oracle/products.txt')
    if record: path.write_text('\n'.join(rows)+'\n')
    assert rows==path.read_text().splitlines()
    return rows,len(products)
