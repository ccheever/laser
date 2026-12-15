# Use the version requested by the pinned Rust checkout for registration.
pin=$(python3 -c 'import json,sys;print(json.load(open(sys.argv[1]))["packageManager"].split("@")[1])' "$RUST_TREE/package.json")
select_bun() {
    local candidate path
    for candidate in "${BUN:-}" "${HOME:-}/.bun-$pin/bin/bun" bun; do
        [[ -n "$candidate" ]] || continue
        path=$(command -v "$candidate") || continue
        if [[ $("$path" --version) == "$pin" ]]; then
            export PATH="$(cd "$(dirname "$path")" && pwd -P):$PATH"
            export BUN="$(command -v bun)"
            [[ $(bun --version) == "$pin" ]] && return 0
        fi
    done
    echo "Bun $pin required for the pinned Exact3 registration test. Set BUN to its executable." >&2
    return 1
}
select_bun
