#!/usr/bin/env bash
# SPDX-License-Identifier: BSD-3-Clause
set -euo pipefail

target=${1:-thumbv7em-none-eabihf}
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT
build=(cargo build --locked --release --target "$target" --message-format=json)
link=(rustc --edition 2021 --target "$target" -C panic=abort -C opt-level=s
      -C link-arg=--entry=probe scripts/offline-probe.rs)
rustc -V
echo "$target"
"${link[@]}" --cfg core_only -o "$out/core"
"${build[@]}" -p libm > "$out/math"
math=$(jq -r 'select(.target.name=="libm") | .filenames[] | select(endswith(".rlib"))' "$out/math")
for profile in bundled-time vsop elp vsop-compact elp-compact vsop-compact,elp-compact; do
    "${build[@]}" --lib --no-default-features --features "$profile" > "$out/build"
    # Check feature unification before dead-code elimination can hide unwanted tables.
    jq -e --arg profile "$profile" 'select(.target.name=="siderust_archive") |
        (.features | sort) == ($profile | split(",") | sort)' "$out/build" >/dev/null
    archive=$(jq -r 'select(.target.name=="siderust_archive") | .filenames[] | select(endswith(".rlib"))' "$out/build")
    mapfile -t deps < <(jq -r 'select(.reason=="compiler-artifact") | .filenames[] | sub("/[^/]+$";"") | "-Ldependency="+.' "$out/build" | sort -u)
    flags=()
    for feature in ${profile//,/ }; do flags+=(--cfg "${feature//-/_}"); done
    "${link[@]}" "${deps[@]}" "${flags[@]}" --extern "siderust_archive=$archive" \
        --extern "libm=$math" -o "$out/$profile"
done
cd "$out"
size core bundled-time vsop elp *compact
for file in core bundled-time vsop elp *compact; do
    echo "$file"
    size -A "$file" | grep -E '^\.(text|rodata|data|bss)\b'
    # Retain real tables, and catch even a single full Earth/Moon dataset
    # leaking into the combined compact probe.
    rodata=$(size -A "$file" | awk '$1 == ".rodata" {print $2}')
    case "$file" in
        vsop|elp) (( rodata > 100000 )) ;;
        *) (( rodata > 4096 && rodata < 32768 )) ;;
    esac
    nm -C "$file" > symbols
    if grep -E '(__rust_alloc|__rdl_alloc|alloc::alloc::)' symbols; then exit 1; fi
    if [[ $file == *compact ]] && grep -E 'siderust_archive::(vsop|elp)::' symbols; then exit 1; fi
done
