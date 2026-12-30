#!/bin/sh
# Apple's system Python cannot load the ASan runtime. Start the same
# framework under a small instrumented executable in this directory.
set -eu
cd "$(dirname "$0")"
build=$(mktemp -d "$PWD/.sanitize.XXXXXX")
trap 'rm -rf "$build"' EXIT
export TMPDIR="$build" PYTHONDONTWRITEBYTECODE=1
export PYTHONHOME=$(/usr/bin/python3 -c 'import sys; print(sys.base_prefix)')
frameworks=$(dirname "$(dirname "$(dirname "$PYTHONHOME")")")
cat > "$build/start.c" <<'EOF'
extern int Py_BytesMain(int, char **);
int main(int argc, char **argv) { return Py_BytesMain(argc, argv); }
EOF
clang -fsanitize=address "$build/start.c" -F"$frameworks" -framework Python3 \
    -Wl,-rpath,"$frameworks" -o "$build/python"
clang -std=c11 -O2 -g -dynamiclib -fsanitize=address,undefined \
    -fno-sanitize-recover=all reference.c -o "$build/reference.dylib"
"$build/python" check.py "$build/reference.dylib" "$@"
