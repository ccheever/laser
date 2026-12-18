# Two one-bit images

Count the pixels that differ between two packed black-and-white
images. Both input slices contain u64 words, low bit first. The
answer is the number of unequal corresponding bits across all words,
returned as u64. Every bit is a pixel. The input slices have equal
length divisible by four words, possibly zero. Return a checked
failure on unequal lengths or incomplete rows. Inputs can be the
same slice or overlap. Never write to them. No heap or scratch
storage. Use one call for the whole image. No conversion, staging
or host loop.

Target Darwin Arm64 on Apple M5 Ultra. Primary sizes per image
are 32, 512, 4096 and 32768 bytes. Aim for expert assembly speed.
Also require correctness up to 65536 bytes and beyond, including
all opposite bits at 65536. The storage alignment guarantee is
only eight bytes. The entire result fits a u64 for u32 word counts.

Deliver a K entry `pub fn different(a:Slice[u64],b:Slice[u64])->u64`
in `pixels.lsrk` and any imported .lsrk files. Keep a readable
portable meaning. Demand your chosen instructions, if possible.
Use `--symbol-prefix blue_` or `gold_` as assigned. Prefer an
exported value-result entry with a status and u64 return if
available. Preserve full checks. Record exact compiler commands,
artifacts and any rejected requests. Describe actual control of
storage, branches, registers and helper boundaries, selection and
proof coverage. Report limitations honestly. No compiler, emitter,
checker, generated code or host-language workarounds.
