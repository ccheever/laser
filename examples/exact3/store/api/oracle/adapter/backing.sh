# Keep the owner and its generated symbols private to this archive.
"$LASER" build "$X/store/api/native/backing.lsrk" --release --lean --owner SaBacking --emit-abi backing
prefix=$(sed -n 's/^size_t \(laser_host_.*\)_size(uint32_t count).*/\1/p' backing/backing.c)
test -n "$prefix"
cp backing/backing.c backing/backing.c.generated
clang -std=c11 -O3 -ffp-contract=off -Ibacking -DOWNER_PREFIX="$prefix" -DCRATE_PREFIX="$id" \
    -c "$common/adapter/backing.c" -o backing.o
ar rcs "lib$id.a" backing.o
sed "s/PREFIX/$id/g" "$common/adapter/backing.rs" > "$S/backing.rs"
