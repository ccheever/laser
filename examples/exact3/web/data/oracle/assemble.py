from pathlib import Path
import os,sys,shutil
import importlib.util


def stage(work,log):
    # Use the lead's import and deduplication rules directly.
    start=Path.cwd()
    try:
        os.chdir('..')
        spec=importlib.util.spec_from_file_location('web_join', 'oracle/join.py')
        join=importlib.util.module_from_spec(spec)
        spec.loader.exec_module(join)
        folder=work/'production'
        if folder.exists(): shutil.rmtree(folder)
        folder.mkdir()
        src=join.assemble(['facts','data'],folder,log)
        return src.rename(folder/'webdata.lsrk')
    finally:
        os.chdir(start)
