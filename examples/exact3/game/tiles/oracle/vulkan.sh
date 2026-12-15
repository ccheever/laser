# Sourced by check.sh. Headless Linux hosts can use an existing Playwright
# SwiftShader installation. Always respect an explicitly selected ICD.
if [[ $(uname) == Linux && -z ${VK_ICD_FILENAMES:-}${VK_DRIVER_FILES:-} ]]; then
    for chrome in "${XDG_CACHE_HOME:-$HOME/.cache}"/ms-playwright/chromium-*/chrome-linux64; do
        if [[ -r "$chrome/vk_swiftshader_icd.json" && -r "$chrome/libvulkan.so.1" ]]; then
            vk="$chrome"
        fi
    done
    if [[ -n ${vk:-} ]]; then
        export LD_LIBRARY_PATH="$vk${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
        export VK_ICD_FILENAMES="$vk/vk_swiftshader_icd.json"
    fi
fi
export XDG_CACHE_HOME="$S/cache" RUST_TEST_THREADS="${RUST_TEST_THREADS:-1}"
