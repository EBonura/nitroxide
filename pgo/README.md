# Check a packaged NitroXide disc

Run the four playback windows against the same disc you plan to ship.
Use a recent PSoXide emulator build with poll tapes and tick logging.

    GATE=/path/to/psoxide-gate bash pgo/cadence.sh /path/to/NitroXide.cue captures/run-1

Choose a new output directory. The script runs the
heavy replay first and stops on the first failed journey or slower window.
Each completed route appends its measured result to summary.csv. Keep the
logs for the image digest and the tick CSVs for timing comparisons.
To check an individual retained tick log, run

    awk -v route=heavy -f pgo/cadence.awk captures/run-1/heavy.csv

The reference is the Linux disc from 352c6f0, SHA-256 prefix f9727b27b615.
The solo routes use pad polls. Split uses refresh ticks since both ports are
active. The first row at the lower bound sets the starting clock. Count
display changes after that row through the upper bound, inclusive.

| Route | Window | Refreshes | Minimum display changes |
|---|---|---:|---:|
| heavy | 3150–3600 | 450 | 406 |
| split | 918–1398 | 480 | 240 |
| train | 396–1200 | 804 | 800 |
| wall | 1500–3290 | 1790 | 1788 |

Every gap between observed changes in the window must be at most two
refreshes. The full heavy window includes the goal replay around polls
3246–3328. Average instruction counts alone can miss that slowdown.
The gate uses CPU rendering with retail timing in the emulator. A pass
still needs separate console verification.
