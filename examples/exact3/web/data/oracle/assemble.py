from pathlib import Path
import os,sys,shutil
import importlib.util


def stage(work,log):
    # Use the lead's import and deduplication rules directly.
    start=Path.cwd()
    try:
        os.chdir('..')
        sys.path.insert(0,str(Path("oracle").resolve()))
        spec=importlib.util.spec_from_file_location('web_join', 'oracle/join.py')
        join=importlib.util.module_from_spec(spec)
        spec.loader.exec_module(join)
        folder=work/'production'
        if folder.exists(): shutil.rmtree(folder)
        folder.mkdir()
        src=join.assemble(['sanitize','facts','data'],folder,log)
        os.chdir(start)
        import diagnostic
        diagnostic.attach(src,log)
        return src.rename(folder/'webdata.lsrk')
    finally:
        sys.path.pop(0)
        os.chdir(start)
