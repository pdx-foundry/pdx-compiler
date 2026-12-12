#!/bin/sh
set -eu
cd "$(dirname "$0")"
steam="${HOME}/Library/Application Support/Steam/steamapps"
game="${STELLARIS_PATH:-$steam/common/Stellaris}"
mod="${MOD_PATH:-$steam/workshop/content/281990/1121692237}"
config="${CONFIG_PATH:-$HOME/Developer/cwtools-stellaris-config/config}"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-${TMPDIR:-/tmp}/wayfinder-10-build}"
cargo build --locked --offline --release
mkdir -p results
for corpus in vanilla mod; do
    root="$game"
    if [ "$corpus" = mod ]; then root="$mod"; fi
    for subtype in first all; do
        for scope in clear keep; do
            output="results/$corpus-$subtype-$scope"
            "$CARGO_TARGET_DIR/release/rule-noise-prototype" "$root" "$config" "$subtype" "$scope" > "$output.tsv" 2> "$output.log"
        done
    done
    "$CARGO_TARGET_DIR/release/rule-noise-prototype" "$root" "$config" all country > "results/$corpus-all-country.tsv" 2> "results/$corpus-all-country.log"
done
for run in 1 2 3 4 5; do
    "$CARGO_TARGET_DIR/release/rule-noise-prototype" "$game" "$config" all keep > /dev/null
done 2> results/vanilla-benchmark.log
python3 review.py
