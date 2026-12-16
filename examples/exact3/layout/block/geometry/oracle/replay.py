from pathlib import Path
import json
import lzma
import sys
import hashlib
from build import geo, library, run, laser, tmp, compile_geo
from run import laser_tests

def blocks(packed):
    points=bytearray()
    rest=bytearray()
    for pos in range(0,len(packed),112):
        row=packed[pos:pos+112]
        if row[0]==18:
            points.extend(row[4:12]+row[64:72])
        else:
            rest.extend(row)
    return [("points",points,16*2000,"lb_point_cases"), ("rest",rest,112*160,"lb_geo_check")]


def generate(data,chunk,call):
    out=[]
    for i in range(0,len(data),chunk):
        literal="".join(f"\\x{b:02x}" for b in data[i:i+chunk])
        out.append(f'pub fn test_lb_g_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn {call}(b"{literal}")\n')
    return "".join(out)


def execute(name,source,expected,mutant=False):
    path=geo/(name+".lsrk")
    path.write_text(source)
    r=laser_tests(path, fail=mutant)
    assert r["arms"]==["native-o3","native-asan-ubsan","pilot"]
    assert r["passed"]+r["failed"]==expected and (r["failed"]>0)==mutant
    print(name,expected,r["failed"],flush=True)
    return {k:r[k] for k in ("passed","failed","arms")}


def replay(packed):
    results={}
    for name,data,chunk,call in blocks(packed):
        code=library+Path("geometry/oracle/point.lsrk").read_text()+generate(data,chunk,call)
        results[name]=execute(name,code,(len(data)+chunk-1)//chunk)
    return results


if __name__=="__main__":
    data=(tmp/"geometry.bin").read_bytes()
    assert lzma.decompress(Path("geometry/oracle/geometry.bin.xz").read_bytes())==data
    print(replay(data))
