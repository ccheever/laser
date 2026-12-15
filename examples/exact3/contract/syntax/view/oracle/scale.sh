rustc --edition 2024 -O -C panic=abort "$view/oracle/scale.rs" "${deps[@]}" -L "$here" --extern "$stock" --extern "adapted=$here/libadapted.rlib" -o scale
./scale | tee scale.log
# The size vector must refuse both audited defects: a whole-text UTF-8 check
# on every step, and whole-document rows allocated for every loan.
scale_defect() {
    local name=$1 from=$2 to=$3
    rm -rf "scale-$name" && mkdir "scale-$name"
    cp -r work "scale-$name/work"
    python3 - "scale-$name/work/contract/syntax/src/parser/bridge.rs" "$from" "$to" <<'PY'
import sys
path,old,new=sys.argv[1:]
code=open(path).read()
assert code.count(old)==1,old
open(path,'w').write(code.replace(old,new))
PY
    pushd "scale-$name" > /dev/null
    rustc --edition 2021 --crate-name adapted --crate-type rlib -C opt-level=2 -C panic=abort work/contract/syntax/src/lib.rs "${deps[@]}" --extern "$motion" -L "$here" --extern "view_ffi=$here/libview_ffi.rlib" -o libadapted.rlib 2> build.log
    rustc --edition 2024 -O -C panic=abort "$view/oracle/scale.rs" "${deps[@]}" -L "$here" --extern "$stock" --extern "adapted=libadapted.rlib" -o scale
    if ./scale > scale.log 2>&1; then
        echo "scale accepted the $name defect"
        exit 1
    fi
    # Only a size assertion counts, never a crash or a differing answer.
    grep -m1 -E '^(superlinear|depth multiplied)' scale.log | sed "s/^/$name: /" | tee -a ../scale-defects.log
    popd > /dev/null
}
: > scale-defects.log
scale_defect revalidate '                checked.get(),' '                false,'
scale_defect document-rows '            rows: vec![],' '            rows: vec![0; p.tokens.len() * 6 + 8],'
