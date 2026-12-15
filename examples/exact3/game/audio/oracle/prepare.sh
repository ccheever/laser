if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
# Shared text helpers only. Case conversion data is outside this dependency.
sed '/^\/\/ Case data/,$d' vendor/base/002/text.lsrk > "$S/expand.lsrk"
cat vendor/data/{types,text,digest,codec}.lsrk vendor/math/{types,shader_fns,shaders/expand}.lsrk >> "$S/expand.lsrk"
cp sampling.lsrk "$S/definitions.lsrk"
