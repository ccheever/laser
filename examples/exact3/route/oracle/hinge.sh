source /Users/ccheever/k-port/lanes/route/lane-env.sh
source oracle/env.sh
"$LASER" test geometry.lsrk
"$LASER" build geometry.lsrk --release --target=native64 --lean --emit-abi "$S/geo"
clang -O3 -ffp-contract=off -c "$S/geo/geometry.c" -o "$S/geo.o"
export ROUTE_BINDINGS="$S/geo/geometry.rs"
route_oracle "$PWD"/oracle/hinge.rs -C link-arg="$S/geo.o" -o "$S/hinge"
"$S/hinge"
