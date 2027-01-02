"""Does an older Clang still take what Laser writes, and does it mean the same there? python3 -B tests/old_clang.py

Ubuntu 24.04 comes with Clang 18, and most of us have a newer one. Of what Laser calls, 18 and 19 lack five builtins, and for a sixth they have a name and no instruction: see NEW in lanes.py and QUIET in rt.h. Here a stand-in
for `clang` says that it is 18 and takes none of these, and some of our searches run with it. And each builtin that Laser names has to be one that 18 has, or the C asks for it first. LLP 0068.007.000 says what was wrong."""
import os, random, re, subprocess as sp, sys, tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
# What 18 has of all that Laser calls, with all of the processor switched on. Put a new name in here once `__has_builtin` has said yes there, or let the C ask for it.
IN_18 = {f"__builtin_{x}" for x in """
add_overflow arm_crc32b arm_crc32cb arm_crc32cd arm_crc32ch arm_crc32cw arm_crc32d arm_crc32h arm_crc32w arm_jcvt arm_yield assume bitreverse16 bitreverse32 bitreverse64 bitreverse8 bswap16
bswap32 bswap64 ceil choose_expr clzll constant_p convertvector ctzll elementwise_abs elementwise_add_sat elementwise_bitreverse elementwise_ceil elementwise_floor elementwise_fma
elementwise_max elementwise_min elementwise_rint elementwise_sqrt elementwise_sub_sat elementwise_trunc expect fabs floor fma fmod frame_address ia32_aesdec128 ia32_aesdeclast128
ia32_aesenc128 ia32_aesenclast128 ia32_aesimc128 ia32_crc32di ia32_crc32hi ia32_crc32qi ia32_crc32si ia32_cvttsd2si64 ia32_pause ia32_pclmulqdq128 ia32_pmaddwd128 ia32_pmovmskb128
ia32_pshufb128 ia32_sha256msg1 ia32_sha256msg2 ia32_sha256rnds2 inf inff memcpy memset mul_overflow nan nanf neon_vcvtd_s64_f64 neon_vcvts_s32_f32 neon_vmull_p64 neon_vmull_v neon_vqtbl1_v
neon_vqtbl1q_v neon_vqtbl2_v neon_vqtbl2q_v neon_vqtbl4_v neon_vqtbl4q_v offsetof popcount popcountll prefetch reduce_add reduce_max reduce_min rint shufflevector sqrt sub_overflow trap
trunc wasm_memory_grow wasm_memory_size
""".split()}
NO_INSTRUCTION = "__builtin_elementwise_canonicalize"       # 18 says that it has this one
NAMES = re.compile(r"__builtin_\w*[a-z0-9](?![\w{])")         # Python puts something behind the others, as they are only the start of a name
ASKED = re.compile(r"__has_builtin\((\w+)\)")


def too_new():
    """What is named in the compiler and in its headers, and nobody knows if 18 has it."""
    sys.path.insert(0, str(HERE.parent))
    from lanes import NEW
    text = "".join(x.read_text() for x in [*HERE.parent.glob("*.py"), *HERE.parent.glob("*.h")])
    return NEW, sorted(set(NAMES.findall(text)) - IN_18 - set(ASKED.findall(text)) - {*NEW, NO_INSTRUCTION})


def main():
    lacks, unknown = too_new()
    wrong = [f"does Clang 18 have {x}? See IN_18" for x in unknown]
    with tempfile.TemporaryDirectory() as d:
        has = " ".join([*(f"-DHAS_{x}=1" for x in [*sorted(IN_18), NO_INSTRUCTION]), *(f"-D{x}=CLANG_18_HAS_NO_{x}" for x in [*lacks, NO_INSTRUCTION])])
        clang = Path(d, "clang")
        clang.write_text(f"#!/bin/sh\nexec {sp.check_output(['sh', '-c', 'command -v clang'], text=True).strip()} -Qunused-arguments -D__clang_major__=18 '-D__has_builtin(x)=HAS_##x' {has} \"$@\"\n")
        clang.chmod(0o755)
        env = {**os.environ, "PATH": f"{d}:{os.environ['PATH']}", "LASER_CACHE": f"{d}/cache"}
        part = random.randrange(300)
        for name, *args in (["lanes.py", random.randrange(1 << 20)], ["nans.py", "--part", f"{part}/900", "--workers", 2], ["two_ops.py", "--part", f"{part}/600", "--workers", 2]):
            done = sp.run([sys.executable, "-B", HERE / name, *map(str, args)], env=env, capture_output=True, text=True)
            print(name, *args, "as Clang 18:", done.stdout.strip().split("\n")[-1][:200])
            wrong += [f"{name}: {(done.stdout + done.stderr)[-1500:]}"] * bool(done.returncode)
    print("\n".join(wrong) or "as it should be")
    return bool(wrong)


if __name__ == "__main__":
    sys.exit(main())
