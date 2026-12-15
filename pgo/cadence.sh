#!/usr/bin/env bash
# Compare the actual retail image to the 352c6f0 Linux release candidate.
set -euo pipefail
disc=${1:?usage: bash pgo/cadence.sh DISC.cue NEW_OUTPUT_DIRECTORY}
out=${2:?provide a new output directory}
gate=${GATE:-psoxide-gate}
here=$(cd "$(dirname "$0")" && pwd)
test -f "$disc"
mkdir -p "$(dirname "$out")"
mkdir "$out"
# The gate resolves tapes relative to the parent of a folder named tests.
mkdir "$out/journeys"
export PSOXIDE_CHECK_GPU_LL_FIFO=1
printf 'route,ticks,flips,max_gap,fps\n' > "$out/summary.csv"
for route in heavy split train wall; do
    script="$here/split-action.toml"
    if [[ $route != split ]]; then
        # Keep generated journeys portable with a relative tape beside each.
        script="$out/journeys/$route.toml"
        cp "$here/$route.pxtape" "$out/journeys/"
        cat > "$script" <<TOML
name = "nx-$route-dualshock"
title = "NitroXide shipping image $route dualshock"
pad = "dualshock"
max_ticks = 20000
[[step]]
tape = "$route.pxtape"
timeout = 18000
[[step]]
checkpoint = "play"
golden = false
[[step.assert]]
kind = "not_flat"
[[step.assert]]
kind = "presenting"
window = 240
min_changes = 30
[[step.assert]]
kind = "pc_not_stuck"
window = 180
[[step.assert]]
kind = "audio"
window = 500
min_peak = 100
TOML
    fi
    "$gate" run "$script" --no-hw --hardware real --jobs 1 --disc "$disc" \
        --out "$out/$route" --tick-log "$out/$route.csv" -v > "$out/$route.log" 2>&1 || {
        tail -20 "$out/$route.log" >&2
        exit 1
    }
    awk -v route="$route" -f "$here/cadence.awk" "$out/$route.csv" | tee -a "$out/summary.csv"
done
