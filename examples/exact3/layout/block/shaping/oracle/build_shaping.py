from run import *
def source():
    return join(["shared.lsrk"]+["shaping/"+f for f in Path("shaping/SOURCES").read_text().splitlines()])
if __name__=="__main__":
    path=tmp/"shape.lsrk"
    path.write_text(source())
    print(run(laser,"build",path,"--target=wasm32","--lean","--release","-o",tmp/"shape.wasm","--json")[:100])
