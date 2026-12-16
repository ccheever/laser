from pathlib import Path
import json, shutil

def build(work,laser,run,record):
    for name in ['branch','branches']:
        shutil.copyfile(name+'.lsrk',work/(name+'.lsrk'))
    result=json.loads(run([laser,'build','branches.lsrk','--owner','AppleBranches','--release','--lean',
                           '--emit-abi','branchesabi','--static-lib','./libbranches.a','--json']))
    assert result['verification_mode']=='lean4'
    lean=result['lean_ir']
    record['branches']={'approved':lean['approved'],'residual':lean['total']-lean['approved']}

def floats(work,src,here,run,count,record):
    original=(src/'apple/src/snapshot.rs').read_text()
    start=original.index('pub unsafe extern "C" fn exact_snapshot_scroll_extent(')
    body=original[start:original.index('\n}',start)+2]
    path=work/'abi/floats.rs'
    pixel=(src/'scene/src/pixel_grid.rs').read_text()
    nearest=pixel[pixel.index('fn nearest('):pixel.index('impl PixelGrid')]
    frame=pixel[pixel.index('    pub fn frame('):pixel.index('#[cfg(test)]')]
    scale=pixel.split('let scale = ',1)[1].split(';',1)[0]
    driver=(here/'oracle/floats.rs').read_text().replace('STOCK_EXTENT',body)
    path.write_text(driver.replace('STOCK_GRID',nearest+'impl PixelGrid {\n'+frame).replace('STOCK_SCALE',scale))
    run(['rustc','--edition=2021','-O','-Awarnings','abi/floats.rs','-L','.','-lstatic=shot','-o','floats'])
    record['extent_bits']=int(run(['./floats',str(count)]))
    assert record['extent_bits']==count
    record['grid_bits']=count
    print('extent and pixel bits',count,flush=True)

def overflow(work,src,here,run,record):
    stock='r.header.base += 1;'
    assert stock in (src/'apple/src/snapshot.rs').read_text()
    template=(here/'oracle/overflow.rs').read_text()
    adapted=(here/'oracle/adapter/wrong.rs').read_text()
    (work/'abi/overflow.rs').write_text(template.replace('STOCK',stock).replace('ADAPTED',adapted))
    record['overflow']={}
    for checks in ('yes','no'):
        for debug in ('yes','no'):
            run(['rustc','--edition=2021','-O','-Awarnings','abi/overflow.rs','-L','.','-lstatic=shot',
                 '-C','overflow-checks='+checks,'-C','debug-assertions='+debug,'-o','overflow'])
            answers=run(['./overflow']).splitlines()
            assert len(answers)==4
            assert answers[-1]==('false 18446744073709551615' if checks=='yes' else 'true 0')
            record['overflow']['checks='+checks+',debug='+debug]=answers
