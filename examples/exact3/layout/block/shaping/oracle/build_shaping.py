from run import *
def source():
    return join(["vendor/layout/api/shared.lsrk",*units,f"vendor/base/{base_snapshot}/text.lsrk","vendor/layout/api/text/paragraph.lsrk","vendor/layout/api/text/shaper.lsrk","shared.lsrk"]+["shaping/"+f for f in Path("shaping/SOURCES").read_text().splitlines()])
if __name__=="__main__":
    path=tmp/"shape.lsrk"
    path.write_text(source())
    print(run(laser,"build",path,"--target=wasm32","--lean","--release","-o",tmp/"shape.wasm","--json")[:100])
