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
    try:
        result=run(*cargo,'--test','blend_constant','--','--test-threads=1','--nocapture',cwd=gpu)
    finally:
        p.write_text(old)
    products=re.findall(r'PRODUCT (.+)',result)
    rows=sorted(set(products))
    assert any(row.endswith('false') for row in products) and any(row.endswith('true') for row in products)
    path=Path('oracle/products.txt')
    if record: path.write_text('\n'.join(rows)+'\n')
    assert rows==path.read_text().splitlines()
    return rows,len(products)
