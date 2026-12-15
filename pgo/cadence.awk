# The gate logs one row per refresh. Solo windows use cumulative pad polls.
# The two-pad journey uses absolute ticks. Wall has only 3291 samples.
function fail(message) {
    failed = 1
    print route ": " message > "/dev/stderr"
    exit 1
}
BEGIN {
    FS = ","
    if (route == "heavy")      { first = 3150; last = 3600; minimum = 406 }
    else if (route == "split") { first = 918;  last = 1398; minimum = 240 }
    else if (route == "train") { first = 396;  last = 1200; minimum = 800 }
    else if (route == "wall")  { first = 1500; last = 3290; minimum = 1788 }
    else fail("unknown route")
}
NR == 1 {
    if ($1 != "boot" || $2 != "tick" || $4 != "bus_cycles" || $7 != "flipped" || $8 != "polls")
        fail("unexpected tick log header")
    next
}
{
    if ($1 != 1 || $2 != NR-1 || $7 !~ /^[01]$/ || $8 !~ /^[0-9]+$/ || $4 !~ /^[0-9]+$/ || $4 <= cycles)
        fail("invalid tick log at row " NR)
    cycles = $4
    pos = route == "split" ? $2 : $8
    if (pos < first || done) next
    if (!start) {
        if (pos != first) fail("missing start")
        start = $2
        clock_start = cycles
        next
    }
    if ($7) {
        flips++
        if (previous && $2-previous > gap) gap = $2-previous
        previous = $2
    }
    if (pos >= last) {
        if (pos != last) fail("missing end")
        done = 1
        ticks = $2-start
        elapsed = cycles-clock_start
    }
}
END {
    if (failed) exit 1
    if (!done || !elapsed) fail("incomplete window")
    printf "%s,%d,%d,%d,%.3f\n", route, ticks, flips, gap, flips*33868800/elapsed
    if (ticks != last-first || flips < minimum || gap > 2)
        fail("expected " last-first " ticks, at least " minimum " flips and at most two ticks between flips")
}
