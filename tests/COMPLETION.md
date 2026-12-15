# Authored feature journeys

Build the gate disc and symbol list with `make gate-disc` (a test disc: the executable takes the song order and the opponent from one fixed seed, so frames that show them compare exactly), then run:

```sh
psoxide-gate run tests/completion-chain.toml --strict
psoxide-gate run tests/completion-two-player-reassignment.toml --strict
psoxide-gate run tests/completion-cars-arenas.toml --strict
psoxide-gate run tests/completion-paints.toml --strict
psoxide-gate run tests/completion-music-brightness.toml --strict
psoxide-gate run tests/completion-movement-inputs.toml --strict
```

The continuous solo chain navigates all six match rules, returns normally from each result, plays a bounded practice match and watches the complete four-show attract cycle with automatic menu return. Separate journeys offer shorter rule-specific replays and a two-pad timed draw. There are three authored selectable cars and eight paints. These journeys use ordinary pad input and read-only shipping observables, with no gameplay-state injection.

Port 2 is a separate boot fixture because the current runner fixes its connection at startup. Swapping sides changes screen assignment: port 1 still drives blue and port 2 still drives orange. The two-player journey checks each port after the swap as well as pause, result and menu return.

Check the shipping disc directly with both controllers connected. These journeys use the visible game without the gate build's RAM receipts.

```sh
psoxide-gate run tests/completion-kickoff-camera.toml --disc path/to/NitroXide.cue --hardware real --no-hw --audit-pad
psoxide-gate run tests/completion-split-steering.toml --disc path/to/NitroXide.cue --hardware real --no-hw --audit-pad
```

The steering journey checks both halves after port 2 swaps sides. Each controller turns in a different direction while the other car is idle. The ball pointer must move to the expected edge of the active view. Holding only the accelerator should fail both pointer checks even if the camera moves.

Run `tests/completion-skip-holds.toml` on the shipping disc to check both controllers during the flyover and replay. A tap on port 2 must leave a carried port 1 press unarmed. Releasing and holding again on port 1 must still advance to kickoff.

Practice preserves the selected time/goal rule and parks the opponent. The authored pause menu has Resume, Settings and Quit, plus Swap for two players. A fresh-match reset is reached through Quit and normal selection. These tests do not assume an unimplemented Restart row or an unlimited practice mode.

Music, Sound, Brightness and Screen X/Y have saved profile values. Arena and Track are session settings. Sound's exact card-write/cold-reboot journey remains `save-repin.toml`. The additional Music/Brightness route proves real card writes and exact loaded setting-row equality.

Screen offsets currently need a CPU-only diagnostic:

```sh
psoxide-gate run tests/completion-supported-settings.toml --no-hw
```

Strict hardware capture reports that screen-offset displays defer to the CPU frame. This is an outstanding runner coverage limitation. Do not call the CPU-only result full renderer acceptance. Likewise, the current runner's CPU3 cell enlarges its CPU1 image; native CPU3 execution remains pending.

`completion-settled-results.toml` preserves both the first results transition and the settled winner screen. The first transition can retain a queued goal banner; twelve normal ticks later the winner heading is clear. Preserve both captures when diagnosing that presentation transition.

Timed and practice kickoff witnesses wait eight neutral ticks before capture and require a non-dark scene. The immediate selection-to-match transition can show only the HUD while the first match ordering table warms up. Historical immediate contacts remain transition evidence; the settled witnesses establish the rendered arena.

NitroXide is an original PS1 game. Its authored rule/control design and fixed-point simulation cases define behavior acceptance. Comparisons to its inspiration remain a separate scope. These journeys establish the fields and contacts they actually check, and do not claim every feature, native CPU3 execution or a completed full-game certificate.

## Sound effect journeys

`sfx-menus`, `sfx-save-ok`, `sfx-save-no-card`, `sfx-garage-two-player`, `sfx-match`, `sfx-goal`, `sfx-final`, `sfx-timed-end` and `sfx-demo` prove that each sound effect is keyed on its event. They use the `spu_kon` assert, which counts SPU key-ons by voice (`voice`, optionally `voice_hi`) and by the sample's SPU address (`addr`), over the whole run or the last `window` ticks, against `min_count` and `max_count`. The runner at the time of writing has no such assert: `tests/psoxide-gate-spu-kon.patch` adds it to `tools/psoxide-gate` (apply it with `git apply` in a PSoXide-emulator checkout at aad98fb). With `PSOXIDE_GATE_KON_LOG=<file>` set the patched runner also writes every key-on as `tick,voice,start,volume,pitch`.

The addresses are where the bank puts each sample: the bank is laid down from 0x1010 in the order of `BANK` in `game/src/audio.rs`, each sample followed by a 16 byte parking block. If a sample is added or resized, the addresses after it move, and the journeys have to follow. Today:

```
hit_punch        0x1010
pickup_coin      0x2c60
explosion_short  0x4870
swoosh           0xa400
ui_move          0xdba0
ui_tick          0xdeb0
ui_select        0xe100
ui_back          0xe8f0
ui_deny          0xef70
ui_chime         0xfae0
ui_saved         0x10fa0
ui_open          0x12070
ui_close         0x128e0
beep             0x13060
go               0x13950
whistle          0x15010
horn             0x19610
crowd_roar       0x1d8a0
crowd_gasp       0x26790
crowd_loop       0x299a0
engine_loop      0x3b760
skid_loop        0x3bbf0
jump             0x44fb0
flip             0x45730
land             0x46610
bounce           0x47000
net              0x47be0
bump             0x490a0
sonic            0x49a90
pad_big          0x4bf90
empty            0x4d840
crowd_cheer      0x4e030
```

```sh
psoxide-gate run tests/sfx-menus.toml --no-hw
psoxide-gate run tests/sfx-match.toml --no-hw
```

They use ordinary pad input and read-only shipping observables, like the rest, and need the no-music gate disc from `make gate-disc`.

## Split-screen frame timing

Use the shipping disc to measure the same 480 fields of two-player action.
The timed workload in `pgo/split-action.toml` starts from cold boot and
holds both controllers to a fixed schedule so slow frames stay in the sample.
The game must reach the kickoff and show exhaust behind both cars. A neutral
second controller after kickoff should fail the lower exhaust check alone.
The state-driven checks for seat ownership are in the separate reassignment test.

From the repository root, run

```sh
psoxide-gate run pgo/split-action.toml --no-hw --hardware real --jobs 1 --tick-log split-action.csv --out split-report
awk -F, '
NR > 1 && $2 == 918 { start=$4 }
NR > 1 && $7 == 1 {
    if ($2 > 918) { flips++; intervals[$2-last]++ }
    last=$2
}
END {
    if (!start || $2 != 1398 || !flips) exit 1
    seconds=($4-start)/33868800
    printf "%d flips, %.2f FPS, %.2f ms per frame\n",flips,flips/seconds,1000*seconds/flips
    for (i in intervals) print i " fields",intervals[i]
}' split-action.csv
```

Check that both cars are driving at field 918 and the three drift checkpoints
are at fields 1078, 1238 and 1398 before comparing disc hashes. For a different
disc, supply its path with `--disc`. The two-player cap is one frame every two
fields. The audio check detects silence only.
