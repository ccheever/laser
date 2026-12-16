"""Load the lead's additional adapters only in the disposable workspace."""
import group_stage, csv,runpy,shutil
from pathlib import Path

def groups(root):
    with (root/'GROUPS.tsv').open() as f:
        for row in csv.DictReader(f,delimiter='\t'):
            name=row['group']
            path=root/name/'oracle/unit.py'
            if path.is_file():
                yield name,runpy.run_path(str(path))

def restore(source,root,tree):
    for name,spec in groups(root):
        for path in spec.get('paths',[]):
            src=source/'apple'/path
            dst=tree/'apple'/path
            if dst.read_bytes()!=src.read_bytes():shutil.copyfile(src,dst)

def install(root,tree,target,run,record):
    for name,spec in groups(root):
        if 'install' not in spec:continue
        if run is not None:
            run(['bash','./check.sh','build'],group_stage.project(root,target/'apple-check',name),rung=1)
        work=target/('apple-unit-'+name)
        with (tree/'apple/src/lib.rs').open('a') as f:
            f.write(f'\n#[allow(dead_code,unused_imports)] #[path="{work}/abi/unit.rs"] mod k_{name};\n')
        build=tree/'apple/build.rs'
        build.write_text(build.read_text().rsplit('}',1)[0]+
            f'    println!("cargo:rustc-link-search=native={work}");\n'
            f'    println!("cargo:rustc-link-lib=static=apple_{name}");\n}}\n')
        spec['install'](tree/'apple')
        record['joint_adapters'].append(name)
