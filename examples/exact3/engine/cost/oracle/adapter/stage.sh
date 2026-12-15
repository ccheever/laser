export EC_BINDINGS="$EC_DIR/abi/cost.rs"
clang -std=c11 -ffp-contract=off -O3 -c "$EC_DIR/abi/cost.c" -o "$EC_DIR/cost.o"
ar rcs "$EC_DIR/libec.a" "$EC_DIR/cost.o"
export EC_WORK="$EC_DIR/adapter"
python3 oracle/workspace.py
python3 oracle/adapter/stage.py
