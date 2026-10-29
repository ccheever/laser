"""Offline direct system-toolchain build of pinned llama.cpp's backend test.

CMake is absent on Studio B. Source lists mirror ggml/src/{,ggml-cpu/,ggml-metal/}CMakeLists.txt.
No downloads except the separately pinned git checkout. Every compiler argv is logged.
"""
from concurrent.futures import ThreadPoolExecutor
import json
from pathlib import Path
import shlex
import subprocess

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "bench/tile/third_party/llama.cpp"
BUILD = ROOT / "bench/tile/.build/llama"


def main():
    BUILD.mkdir(parents=True, exist_ok=True)
    gg = SRC / "ggml/src"
    base = ["ggml.c", "ggml.cpp", "ggml-alloc.c", "ggml-backend.cpp", "ggml-opt.cpp",
            "ggml-threading.cpp", "ggml-quants.c", "gguf.cpp", "ggml-backend-dl.cpp", "ggml-backend-reg.cpp"]
    cpu = ["ggml-cpu.c", "ggml-cpu.cpp", "repack.cpp", "hbm.cpp", "quants.c", "traits.cpp",
           "amx/amx.cpp", "amx/mmq.cpp", "binary-ops.cpp", "unary-ops.cpp", "vec.cpp", "ops.cpp",
           "arch/arm/quants.c", "arch/arm/repack.cpp"]
    metal = ["ggml-metal.cpp", "ggml-metal-device.m", "ggml-metal-device.cpp",
             "ggml-metal-common.cpp", "ggml-metal-context.m", "ggml-metal-ops.cpp"]
    # Only add the eight requested shapes to upstream test cases; the perf loop is untouched.
    test = (SRC / "tests/test-backend-ops.cpp").read_text()
    marker = "static std::vector<std::unique_ptr<test_case>> make_test_cases_perf() {\n    std::vector<std::unique_ptr<test_case>> test_cases;"
    added = "\n    for (auto type_b : {GGML_TYPE_F32, GGML_TYPE_F16}) {\n"
    for n, k in [(2048,2048),(512,2048),(8192,2048),(2048,8192)]:
        added += f"        test_cases.emplace_back(new test_mul_mat(GGML_TYPE_Q4_0,type_b,{n},1,{k},{{1,1}},{{1,1}}));\n"
    added += "    }\n"
    assert marker in test
    test = test.replace(marker, marker + added)
    (BUILD / "test-backend-ops.cpp").write_text(test)
    # Correctness mode uses the same shape list as perf.
    test = test.replace("auto test_cases = make_test_cases_eval();", "auto test_cases = make_test_cases_perf();")
    (BUILD / "test-backend-ops.cpp").write_text(test)
    includes = [SRC/"ggml/include", gg, gg/"ggml-cpu", gg/"ggml-metal"]
    flags = ["-O3", "-DNDEBUG", "-DGGML_USE_CPU", "-DGGML_USE_METAL", "-DGGML_USE_ACCELERATE",
             "-DACCELERATE_NEW_LAPACK", "-DACCELERATE_LAPACK_ILP64", "-DGGML_SCHED_MAX_COPIES=4",
             '-DGGML_VERSION="0.9.5"', '-DGGML_COMMIT="0c1f39a9"', "-D_DARWIN_C_SOURCE", "-mcpu=apple-m1"] + ["-I"+str(p) for p in includes]
    sources = [gg/p for p in base] + [gg/"ggml-cpu"/p for p in cpu] + [gg/"ggml-metal"/p for p in metal] + [BUILD/"test-backend-ops.cpp"]
    commands = []
    objects = []
    for idx, src in enumerate(sources):
        obj = BUILD / f"{idx}-{src.stem}.o"
        objects.append(obj)
        cmd = ["xcrun", "clang" if src.suffix in (".c", ".m") else "clang++"]
        cmd += ["-std=c11" if src.suffix in (".c", ".m") else "-std=c++17"] + flags
        cmd += ["-c", str(src), "-o", str(obj)]
        commands.append(cmd)
    link = ["xcrun", "clang++", *map(str,objects), "-framework", "Foundation", "-framework", "Metal",
            "-framework", "MetalKit", "-framework", "Accelerate", "-o", str(BUILD/"test-backend-ops")]
    (ROOT/"bench/tile/results/llama-build-commands.json").write_text(json.dumps(commands+[link], indent=2)+"\n")
    def compile_one(cmd):
        print(shlex.join(cmd), flush=True)
        subprocess.run(cmd, check=True)
    with ThreadPoolExecutor(max_workers=4) as pool:
        list(pool.map(compile_one, commands))
    subprocess.run(link, check=True)
    harness = BUILD / "llama-bench.o"
    compile_cmd = ["xcrun", "clang++", "-std=c++17", "-fobjc-arc", *flags, "-c",
                   str(ROOT/"bench/tile/llama_bench.mm"), "-o", str(harness)]
    harness_link = ["xcrun", "clang++", *map(str,objects[:-1]), str(harness),
                    str(ROOT/"bench/tile/.build/metal-timestamps.dylib"),
                    "-framework", "Foundation", "-framework", "Metal", "-framework", "MetalKit",
                    "-framework", "Accelerate", "-o", str(BUILD/"llama-bench")]
    (ROOT/"bench/tile/results/llama-build-commands.json").write_text(
        json.dumps(commands+[link,compile_cmd,harness_link], indent=2)+"\n")
    compile_one(compile_cmd)
    subprocess.run(harness_link, check=True)
    # Runtime Metal compilation reads sources adjacent to the executable.
    (BUILD/"ggml-common.h").write_bytes((gg/"ggml-common.h").read_bytes())
    for file in ("ggml-metal.metal", "ggml-metal-impl.h"):
        (BUILD/file).write_bytes((gg/"ggml-metal"/file).read_bytes())


if __name__ == "__main__":
    main()
