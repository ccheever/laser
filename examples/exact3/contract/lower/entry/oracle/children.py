from pathlib import Path
import shutil
def generate(work,tree,run,count):
    src=tree/'contract/lower/src'
    lib=(src/'lib.rs').read_text()
    table=(src/'tables.rs').read_text()
    div=table[table.index('pub(crate) fn is_div('):].split('\n}',1)[0]+'\n}'
    below=lib[lib.index('        let below = match step.rows {'):lib.index('        let row_depth = std::mem::replace')]
    group=next(line for line in lib.splitlines() if 'let group = parent_tag ==' in line)
    (work/'child_stock.rs').write_text('mod tables {\n'+div+'\n}\nimpl Lower {\n'+
        'fn child(&self,step:Step,parent_tag:Option<&str>)->u32 {\n'+below+group+
        '\n(below as u32)|((group as u32)<<8)\n}\n}\n')
    shutil.copyfile(Path(__file__).with_name('child.rs'),work/'child.rs')
    run('rustc','--edition=2024','-O','-C','panic=abort','child.rs','-L',work,'-l','static=entry','-o','child')
    return run('./child',str(count)).strip()

def legacy(work,run,count):
    folder=work/'batches'
    src=(folder/'driver.rs').read_text()
    marker='        assert_eq!(expected,actual,'
    assert src.count(marker)==1
    src=src.replace(marker,'        assert_eq!(expected,single(built,&groups),"case {i} {groups:?}");\n'+marker)
    (folder/'legacy.rs').write_text(src+Path(__file__).with_name('legacy.rs').read_text())
    run('rustc','--edition=2024','-O','-C','panic=abort','legacy.rs','-L',work,'-l','static=entry','-l','static=batches','-o','legacy',cwd=folder)
    return run('./legacy',str(count),cwd=folder).strip()
