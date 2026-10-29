#!/bin/sh
# Network use is limited to MLX installation and the pinned llama.cpp checkout.
set -eux
cd "$(dirname "$0")/../.."
mkdir -p bench/tile/third_party/raw bench/tile/results bench/tile/.build
python3 -m venv bench/tile/.venv
bench/tile/.venv/bin/python -m pip install --no-cache-dir mlx==0.29.3 mlx-metal==0.29.3
if [ -d bench/tile/third_party/llama.cpp ] && [ ! -L bench/tile/third_party/llama.cpp ]; then
    mv bench/tile/third_party/llama.cpp bench/tile/third_party/raw/llama.cpp
fi
if [ ! -d bench/tile/third_party/raw/llama.cpp ]; then
    git clone --depth 1 --branch b7999 https://github.com/ggml-org/llama.cpp.git bench/tile/third_party/raw/llama.cpp
fi
if [ ! -e bench/tile/third_party/llama.cpp ]; then
    ln -s raw/llama.cpp bench/tile/third_party/llama.cpp
fi
test "$(git -C bench/tile/third_party/llama.cpp rev-parse HEAD)" = 0c1f39a9ae68d502bc73b2901e6985ae9f4557a1
