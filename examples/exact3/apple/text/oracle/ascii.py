"""Observe the exact Swift input stream, including negative controls."""
from replay import *

def swift():
    apple=Path(os.environ['RUST_TREE'])/'apple'
    tests=(apple/'tests/ascii_measure.rs').read_text()
    harness=tests.split('const HARNESS: &str = r#"')[1].split('"#;')[0]
    source=(apple/'swift/TextMeasureTypography.swift').read_text()
    table='final class AsciiGlyphTable {'+source.split('final class AsciiGlyphTable {')[1].split('final class TextMeasurementResources')[0]
    # Keep the original answer and observe the loan just before returning.
    wrapper='''let result = original(bytes, start: start, count: count)
    print("Q", start, count, result?.bitPattern ?? UInt64.max, Array(bytes).map { String($0) }.joined(separator: ","))
    return result
  }

  func original(_ bytes: UnsafeBufferPointer<UInt8>, start: Int, count: Int) -> CGFloat? {'''
    table=table.replace('CGFloat? {','CGFloat? {\n    '+wrapper).replace('advances = adv','''advances = adv
    print("T", Self.bytes.map { String(adv[Int($0)].bitPattern) }.joined(separator: ","))''')
    (work/'main.swift').write_text(harness)
    (work/'Table.swift').write_text('import AppKit\nimport CoreText\n'+table)
    run(['xcrun','swiftc','-module-cache-path',work/'swift-cache','Table.swift','main.swift','-o','glyphs'])
    return run(['./glyphs'])

def replay(data):
    cases=[]
    total=0
    for i,part in enumerate(data.split('T ')[1:]):
        table,*requests=part.strip().splitlines()
        lines=['var w: FixedArray[u64, 17]=fixed_new()']
        lines += [f'w[{j}]={v}' for j,v in enumerate(table.split(','))]
        for row in requests:
            _,start,n,answer,raw=row.split(' ',4) if row.count(' ')==4 else [*row.split(),'']
            value=octets(map(int,raw.split(','))) if raw else 'b""'
            lines.append(f'if apple_text_ascii(data: {value}, start: {start}, count: {n}, widths: w.as_slice())!={answer}: return false')
            total+=1
        cases.append(test('ascii_'+str(i),lines+['return true']))
    assert cases and total
    return ''.join(cases),total

def sources():
    yield (root/"oracle/ascii_private.lsrk").read_text()
    apple=Path(os.environ['RUST_TREE'])/'apple/swift'
    for i,file in enumerate(['Applier','TextMeasureLabel','TextMeasureTypography']):
        data=(apple/(file+'.swift')).read_bytes()
        yield test('swift_'+file,[f'return apple_text_swift(s: {octets(data)}, file: {i})'])

def code():
    return select(root/'vendor/base/text.lsrk','base_scalar base_validate')+library('ascii')

if __name__=='__main__':
    rows=swift()
    (root/'oracle/glyphs.txt').write_text(rows)
    tests,n=replay(rows)
    print(n,check('ascii_test',code()+tests+''.join(sources())))

def million():
    (work/'ascii.lsrk').write_text(code())
    result=json.loads(run([laser,'build','ascii.lsrk','--release','--lean','--emit-abi','asciiabi',
                           '--symbol-prefix','appleascii_','--static-lib','libappleascii.a','--json']))
    assert result['ok'] and result['verification_mode']=='lean4'
    shutil.copyfile(root/'oracle/million.rs',work/'million.rs')
    run(['rustc','--edition=2021','-O','million.rs','-Lnative=.','-lstatic=appleascii','-o','million'])
    count=int(run(['./million']))
    assert count>=1000000
    return dict(per_entry=count,entries=['apple_text_ascii','apple_text_swift'],approved=result['lean_approved'],
                residual=result['lean_total']-result['lean_approved'])
