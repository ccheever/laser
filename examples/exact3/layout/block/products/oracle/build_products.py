from run import *
import runpy
def source():
    return runpy.run_path("frame/oracle/build_frame.py")["source"]()+join(["products/"+f for f in Path("products/SOURCES").read_text().splitlines()])
