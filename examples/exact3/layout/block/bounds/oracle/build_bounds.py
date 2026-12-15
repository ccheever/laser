from run import *
import runpy
def source():
    return runpy.run_path("frame/oracle/build_frame.py")["source"]()+join(["bounds/"+f for f in Path("bounds/SOURCES").read_text().splitlines()])
