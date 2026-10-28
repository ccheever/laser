"""Pin local toolchain/header/source identities without making network requests."""
import datetime
import hashlib
import json
import os
from pathlib import Path
import platform
import subprocess

ROOT = Path(__file__).resolve().parents[2]


def main():
    os.chdir(ROOT)
    commands = []
    def command(argv):
        commands.append(argv)
        return subprocess.check_output(argv, text=True).strip()
    sdk = Path(command(["xcrun", "--sdk", "macosx", "--show-sdk-path"]))
    resource = Path(command(["xcrun", "metal", "-print-resource-dir"]))
    hardware = json.loads(command(["system_profiler", "-json", "SPHardwareDataType", "SPDisplaysDataType"]))
    allowed = {"_name", "chip_type", "machine_model", "machine_name", "number_processors", "physical_memory",
               "sppci_model", "sppci_cores", "spdisplays_mtlgpufamilysupport"}
    filtered = {k: [{key: value for key,value in row.items() if key in allowed} for row in rows]
                for k, rows in hardware.items()}
    headers = [resource/"include/metal"/s for s in ("metal_simdgroup_matrix", "metal_tensor", "metal_cooperative_tensor")]
    headers += [sdk/"System/Library/Frameworks/MetalPerformancePrimitives.framework/Headers"/s
                for s in ("MetalPerformancePrimitives.h", "MPPTensorOpsMatMul2d.h")]
    headers += [sdk/"System/Library/Frameworks/Metal.framework/Headers"/s
                for s in ("MTLDevice.h", "MTLLibrary.h", "MTLComputePipeline.h", "MTLCommandBuffer.h")]
    headers += [sdk/"System/Library/Frameworks/MetalPerformanceShaders.framework/Frameworks/MPSMatrix.framework/Headers/MPSMatrixMultiplication.h"]
    pin = dict(utc=datetime.datetime.now(datetime.timezone.utc).isoformat(), load=os.getloadavg(),
               python=platform.python_version(), node=command(["node","--version"]), machine=filtered,
               macos=command(["sw_vers"]), sdk=str(sdk), metal_resource_dir=str(resource),
               metal_version=command(["xcrun","metal","--version"]), clang=command(["xcrun","clang++","--version"]),
               repository_head=command(["git","rev-parse","HEAD"]),
               llama_commit=command(["git","-C","bench/tile/third_party/llama.cpp","rev-parse","HEAD"]),
               llama_status=command(["git","-C","bench/tile/third_party/llama.cpp","status","--porcelain"]),
               mlx_pins=command(["bench/tile/.venv/bin/python","-m","pip","freeze"]),
               headers=[dict(path=str(p),sha256=hashlib.sha256(p.read_bytes()).hexdigest()) for p in headers],
               sources=[dict(path=str(p.relative_to(ROOT)),sha256=hashlib.sha256(p.read_bytes()).hexdigest())
                        for p in sorted((ROOT/"bench/tile").iterdir()) if p.suffix in (".mm",".metal",".inc",".py",".sh")])
    (ROOT/"bench/tile/results/environment.json").write_text(json.dumps(pin,indent=2)+"\n")
    (ROOT/"bench/tile/results/environment-commands.json").write_text(json.dumps(commands,indent=2)+"\n")


if __name__ == "__main__":
    main()
