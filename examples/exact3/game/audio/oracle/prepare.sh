if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
# Shared text helpers only. Case conversion data is outside this dependency.
sed '/^\/\/ Case data/,$d' vendor/base/003/text.lsrk > "$S/expand.lsrk"
cat vendor/data/{types,text,digest,codec}.lsrk vendor/math/{types,shader_fns,shaders/expand}.lsrk >> "$S/expand.lsrk"
cp sampling.lsrk "$S/definitions.lsrk"
# Fixed-target builds require the declarations in the same unit.
grep -hv '^from ' vendor/base/003/{fields,number}.lsrk >> "$S/expand.lsrk"
# The float sampler is the core port. Its colour and WGSL exports are unused.
sed '/^pub fn gc_sampling_exact_colour_weight/,/^@export_abi/{ /^@export_abi/!d; }
     /^pub fn gc_sampling_exact_track_colour/,$d' vendor/core/motion/sampling.lsrk |
    grep -v '^@export_abi' >>"$S/definitions.lsrk"
