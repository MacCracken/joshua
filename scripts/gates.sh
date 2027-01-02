#!/usr/bin/env bash
# gates.sh — every check that there is. CI runs this script, a job for each group of parts.
#
#   bash scripts/gates.sh                    # everything; logs in build/gates/
#   bash scripts/gates.sh hygiene elf        # some parts
#   JOBS=8 bash scripts/gates.sh             # as many steps at a time; 4 otherwise
#
# The parts:
#   hygiene   format, line length, comments, the program builds without a warning and runs, links between documents
#   ledger    scripts/ledger.py: nothing of 0.2.0 is missing that is due, and every number has a source
#   oracle    exact arithmetic, the references by two methods, faults planted in them, and the judge that `truth` uses
#   dist      dist/ is current, and a program in a project of its own can use it, on every target that can run here, with
#             logging and without
#   truth     the port's own answers (tests/answers.cyr) against the oracle
#   elf, bounds, aarch64, pe    every suite on x86_64, with checked bounds, on aarch64 (qemu) and on Windows (wine)
#   bench     every *.bcyr runs. How fast is for whoever reads it, on a quiet machine
#   fuzz      every *.fcyr, twice, with memory poisoned in two ways: a write past a block is seen, and a read as well
# After them, `same` compares what the suites printed on each target with x86_64, and what tests/answers.cyr answers there: every
# line has to be equal. Suites, benchmarks and fuzzers may lie in folders under tests/, each with a test.cyml.
#
# - lib/ is held to cyrius.lock before anything else. A build fills it again, and would repair what this has to find.
# - The gate says what is wrong and changes nothing. All it writes is under build/.
# - What cannot be looked at is SKIPPED by name, never passed in silence. In CI a missing tool is a failure.
# - wine can lose output and still exit 0, so a suite counts only with its summary, and with x86_64's lines.
# scripts/gates_faults.py plants a fault for each check, and this script has to object to every one.
# The first version of kiran's gates (1d1a638) is where this comes from.
set -u
cd "$(dirname "$0")/.." || exit 2
OUT=build/gates
mkdir -p "$OUT"
export WINEDEBUG=-all
JOBS=${JOBS:-4}

have() { command -v "$1" > /dev/null; }
bad() { echo "FAILED: $*"; exit 1; }
lacks() { [ -z "${CI:-}" ] || bad "$1, and CI has to have it"; echo "SKIPPED: $1"; } # something is missing here
every() { find tests -name "*.$1" | sort; }                                          # all files of a kind, none with a blank in its name
name_of() { local n=${1#tests/}; n=${n%.*}; echo "${n//\//-}"; }                      # tests/logging/level.tcyr is logging-level
room() { while [ "$(jobs -rp | wc -l)" -ge "$JOBS" ]; do wait -n; done; }            # until one more may start

part_hygiene() {
    local f
    for f in $(find src tests docs/examples scripts -name '*.*cyr' 2> /dev/null | sort); do
        cyrius fmt --check "$f" > /dev/null 2>&1 || bad "format of $f"
        # The consumers include dist/, which they only find in their own project: `dist` lints them there.
        [[ $f == tests/consumer*.cyr ]] || ! cyrius lint "$f" 2>&1 | grep 'warn line\|^error' || bad "lint of $f"
        ! cyrius doc --check "$f" 2>&1 | grep 'undocumented:' || bad "a function without a comment in $f"
    done
    cyrius build src/main.cyr "$OUT/joshua" > "$OUT/build.log" 2>&1 || { tail -5 "$OUT/build.log"; bad "the program does not build"; }
    ! grep 'warning:' "$OUT/build.log" || bad "warnings in the program"
    "$OUT/joshua" > "$OUT/joshua.log" 2>&1 || bad "the program does not run"
    cyrius vet src/main.cyr > "$OUT/vet.log" 2>&1 || { tail -5 "$OUT/vet.log"; bad "cyrius vet"; }
    # What is compiled here gets the library's modules by [build], and the bundles by [lib] and [lib.<name>].
    [ "$(listed build)" = "$(listed lib)" ] || bad "[build] and [lib] in cyrius.cyml have other modules"
    diff <(for f in $(sed -n 's/^\[\(lib.*\)\]$/\1/p' cyrius.cyml); do listed "$f"; done | sort) <(find src -name '*.cyr' ! -name main.cyr | sort) || bad "a module of src/ is in no bundle, or in two of them"
    named lib.feelings tests/feelings/test.cyml tests/feelings_logging/test.cyml
    named lib.creatures tests/creatures/test.cyml tests/creatures_logging/test.cyml
    named lib.navigation tests/navigation/test.cyml tests/navigation_logging/test.cyml
    named "lib.feelings lib.creatures" tests/rivals/test.cyml
    named "lib.feelings lib.creatures lib.navigation" tests/answers.cyr
    python3 scripts/check_docs.py || bad "links"
}

part_ledger() { python3 scripts/ledger.py --check || bad "the ledger"; }
part_oracle() {
    if ! python3 -c 'import ctypes; ctypes.CDLL("libmpfr.so.6")' 2> /dev/null; then
        lacks "no libmpfr.so.6"
        return
    fi
    python3 scripts/oracle/exact_check.py || bad "exact arithmetic"
    python3 scripts/oracle/cross.py "${CASES:-30}" || bad "the two methods differ"
    python3 scripts/oracle/faults.py > "$OUT/oracle-faults.log" 2>&1 || { grep -v '^caught' "$OUT/oracle-faults.log"; bad "a fault in the oracle gets past it"; }
    tail -1 "$OUT/oracle-faults.log"
    python3 scripts/oracle/sweep.py --self-test || bad "the judge"
}
answers() { # answers <program> [flags...]: builds tests/answers.cyr
    local out=$1
    shift
    cyrius build "$@" tests/answers.cyr "$out" > "$out.log" 2>&1 || { tail -5 "$out.log"; bad "the answers do not build"; }
    ! grep 'warning:' "$out.log" || bad "warnings in the answers"
}
listed() { sed -n "/^\[$1\]/,/^]/s/^    \"\(src\/.*\)\",\$/\1/p" cyrius.cyml; } # the modules of a section of cyrius.cyml
named() { # named <sections> <file>...: whether each of these lists the modules of these bundles, for who compiles them here
    local these=$1 one f
    shift
    for f in "$@"; do
        diff <(for one in $these; do listed "$one"; done) <(sed -n 's/^include "\(src\/.*\)"$/\1/p; s/^ *"..\/..\/\(src\/.*\)",$/\1/p' "$f") || bad "$f and [$these] in cyrius.cyml have other modules"
    done
}
consumers() { # the same as consumer for each program, while others are built
    beside consumer "invalid parameter: a strange game" "lib/hisab.cyr lib/abaco.cyr lib/tyche.cyr" "$@"
    beside consumer_feelings "Bea is happy, too" "lib/hisab.cyr lib/abaco.cyr lib/tyche.cyr lib/bhava-f64.cyr" "$@"
    beside consumer_creatures "a deer has eaten" "lib/hisab.cyr lib/abaco.cyr lib/tyche.cyr lib/jantu.cyr" "$@"
    beside consumer_navigation "the guard is behind the wall" "lib/hisab.cyr lib/abaco.cyr lib/tyche.cyr lib/raasta.cyr" "$@"
}
consumer() { # consumer <program> <what it says> <what it lists itself, beside dist/> <name> <how to run> <more stdlib modules> [flags...]
    # Builds tests/<program>.cyr in a project of its own, and runs it.
    local program=$1 says=$2 stands_on=$3
    shift 3
    local d="$OUT/$program-$1" how=$2 leaves="\"syscalls\", \"alloc\"$3" log="$OUT/$program-$1.log" leaf
    # shellcheck disable=SC2013,SC2086 # names without blanks
    for leaf in $(grep -hv '^#' dist/*.deps) $(sed -n 's|^include "lib/\(.*\)\.cyr"$|\1|p' $stands_on | sort -u); do leaves="$leaves, \"$leaf\""; done
    rm -rf "$d"
    mkdir -p "$d/build"
    printf '[package]\nname = "consumer"\nversion = "0.0.0"\ncyrius = "%s"\n[build]\nentry = "main.cyr"\noutput = "build/consumer"\n[deps]\nstdlib = [%s]\n' \
        "$(sed -n 's/^cyrius = "\(.*\)"/\1/p' cyrius.cyml)" "$leaves" > "$d/cyrius.cyml"
    cp "tests/$program.cyr" "$d/main.cyr"
    (cd "$d" && cyrius deps) > "$log" 2>&1 || { tail -3 "$log"; bad "the consumer's dependencies"; }
    # shellcheck disable=SC2086 # files without blanks
    cp $stands_on dist/*.cyr "$d/lib/"
    ! (cd "$d" && cyrius lint main.cyr 2>&1) | grep 'warn line\|^error' || bad "lint of tests/$program.cyr"
    shift 3
    (cd "$d" && cyrius build "$@" main.cyr build/consumer.exe) >> "$log" 2>&1 || { tail -5 "$log"; bad "$program.cyr does not build with dist/ $*"; }
    ! grep 'warning:' "$log" || bad "warnings in $program.cyr with dist/ $*"
    # shellcheck disable=SC2086 # nothing, or a command
    $how "$d/build/consumer.exe" > "$d/told" 2> /dev/null || bad "$program.cyr goes wrong with dist/ $*"
    [ "$(tr -d '\r' < "$d/told")" = "$says" ] || bad "$program.cyr says something else with dist/ $*"
}
beside() { # the same as consumer, while others are built
    room
    { (consumer "$@") || touch "$OUT/consumer.failed"; } &
}
part_dist() {
    local on="x86_64"
    cyrius distlib --all --check > "$OUT/dist.log" 2>&1 || { tail -5 "$OUT/dist.log"; bad "dist/ is not current: run cyrius distlib --all"; }
    rm -f "$OUT/consumer.failed"
    consumers x86_64 "" ""
    consumers logging "" ', "sakshi", "io"' -D JOSHUA_LOGGING
    if have qemu-aarch64; then consumers aarch64 qemu-aarch64 "" --aarch64; on="$on, aarch64"; fi
    if have wine; then wine_ready; consumers pe wine "" --win; on="$on, Windows"; fi
    wait
    [ ! -e "$OUT/consumer.failed" ] || exit 1
    echo "dist/ is current, and programs can use it on $on"
}
part_truth() {
    answers "$OUT/answers"
    python3 scripts/oracle/sweep.py "$OUT/answers" "${CASES:-200}" > "$OUT/truth.log" 2>&1 || { grep -A2 -E '[1-9][0-9]* wrong  |without an answer' "$OUT/truth.log" | head -12; bad "an answer past 1 ulp, another decision, or none"; }
    tail -1 "$OUT/truth.log"
}

suites() { # suites <name> [flags...]: every suite, each with a log of its own
    local name=$1 dir="$OUT/$1" f s
    shift
    mkdir -p "$dir"
    rm -f "$dir"/*.log "$dir"/*.failed # a suite that is gone must not be counted
    for f in $(every tcyr); do
        s=$(name_of "$f")
        room
        { cyrius test "$@" "$f" > "$dir/$s.log" 2>&1 || touch "$dir/$s.failed"; } &
    done
    wait
    for f in $(every tcyr); do
        s=$(name_of "$f")
        [ ! -e "$dir/$s.failed" ] || { grep -E 'FAIL|error' "$dir/$s.log" | head -10; bad "$s on $name"; }
        grep -qE '^[1-9][0-9]* passed, 0 failed \(' <(tr -d '\r' < "$dir/$s.log") || bad "$s didn't run on $name"
        ! grep 'warning:' "$dir/$s.log" || bad "warnings in $s on $name"
    done
    # What the suites say themselves begins with the first group's name; before it stands what cyrius says.
    for f in "$dir"/*.log; do
        basename "$f" .log
        tr -d '\r' < "$f" | sed -n '/^=== /,$p'
    done > "$OUT/$name.told"
    answers "$dir/answers" "$@"
    python3 scripts/oracle/sweep.py --calls > "$OUT/calls"
    case $name in
        aarch64) qemu-aarch64 "$dir/answers" < "$OUT/calls" ;;
        pe) wine "$dir/answers" < "$OUT/calls" 2> /dev/null | tr -d '\r' ;;
        *) "$dir/answers" < "$OUT/calls" ;;
    esac >> "$OUT/$name.told" || bad "the answers on $name"
    awk '/^[0-9]+ passed, [0-9]+ failed \(/ { s += $1; n++ } END { print n " suites, " s " checks" }' "$OUT/$name.told"
}
part_elf() { suites elf; }
part_bounds() { suites bounds --bounds; }
part_aarch64() { if have qemu-aarch64; then suites aarch64 --aarch64; else lacks "no qemu-aarch64"; fi; }
wine_ready() {
    # A Wine of its own, so that nobody's settings count, with a server that stays until the part ends. Or the one that
    # WINEPREFIX names, which is then left alone. Distributions keep the server outside of the PATH.
    [ -z "${WINEPREFIX:-}" ] || return 0
    export WINEPREFIX="$PWD/$OUT/wine"
    [ -f "$WINEPREFIX/system.reg" ] || { mkdir -p "$WINEPREFIX" && wine wineboot -i > /dev/null 2>&1; }
    WINESERVER=$(command -v wineserver || find /usr/lib /usr/lib64 /usr/libexec /opt -name 'wineserver*' -type f -perm -u+x 2> /dev/null | sort | head -1)
    [ -n "$WINESERVER" ] || bad "no wineserver"
    timeout 60 "$WINESERVER" -w || bad "a server is still there from another run: WINEPREFIX=$WINEPREFIX wineserver -k ends it"
    "$WINESERVER" -p
    trap '"$WINESERVER" -k' EXIT
}
part_pe() {
    if ! have wine; then
        lacks "no wine"
        return
    fi
    wine_ready
    suites pe --win
}
part_bench() {
    local f log
    for f in $(every bcyr); do
        log="$OUT/bench-$(name_of "$f").log"
        cyrius bench "$f" > "$log" 2>&1 || { tail -5 "$log"; bad "the benchmarks in $f"; }
        ! grep 'warning:' "$log" || bad "warnings in $f"
    done
    echo "$(every bcyr | wc -l) files with benchmarks"
}
part_fuzz() {
    local f log
    rm -f "$OUT"/fuzz-*.failed
    # All of them before the first one starts: `bad` ends this part, and nothing may be running then.
    for f in $(every fcyr); do
        # Without one of the two nobody looks at the last block, and a write past its end gets through.
        grep -qE '^[^#]*(assert_summary|poison_sweep)\(\)' "$f" || bad "$f ends without assert_summary() or poison_sweep()"
    done
    for f in $(every fcyr); do
        log="$OUT/fuzz-$(name_of "$f")"
        room
        { cyrius fuzz --poison=ab "$f" > "$log.log" 2>&1 || touch "$log.failed"; } &
    done
    wait
    for f in $(every fcyr); do
        log="$OUT/fuzz-$(name_of "$f")"
        [ ! -e "$log.failed" ] || { tail -5 "$log.log"; bad "fuzzing, $f"; }
        ! grep 'warning:' "$log.log" || bad "warnings in $f"
    done
    echo "$(every fcyr | wc -l) fuzzers"
}

PARTS=("$@")
[ $# -gt 0 ] || PARTS=(hygiene ledger oracle dist truth elf bounds aarch64 pe bench fuzz)
for p in "${PARTS[@]}"; do
    declare -F "part_$p" > /dev/null || { echo "gates.sh: there is no part '$p'" >&2; exit 2; }
done
FAILED=0
SKIPPED=()
if ! cyrius deps --verify > "$OUT/lock.log" 2>&1; then
    grep -iE 'mismatch|error|missing|differ' "$OUT/lock.log" | head -5
    echo "=== lock: FAILED"
    echo "    lib/ is not what cyrius.lock says. \`cyrius deps\` fills it again."
    exit 1
fi
echo "=== lock: ok"
# One after the other: a part shares its room among its own steps, and they share lib/ and build/.
for p in "${PARTS[@]}"; do
    SECONDS=0
    if ! ("part_$p") > "$OUT/$p.out" 2>&1; then
        echo "=== $p: FAILED (${SECONDS} s)"
        FAILED=1
    elif grep -q '^SKIPPED' "$OUT/$p.out"; then
        echo "=== $p: skipped"
        SKIPPED+=("$p")
    else
        echo "=== $p: ok (${SECONDS} s)"
    fi
    sed 's/^/    /' "$OUT/$p.out"
done
RAN=" ${PARTS[*]} "
for t in bounds aarch64 pe; do
    [[ $RAN == *" elf "* && $RAN == *" $t "* ]] || continue
    ! grep -q 'SKIPPED\|FAILED' "$OUT/$t.out" "$OUT/elf.out" || continue
    if diff "$OUT/elf.told" "$OUT/$t.told" > "$OUT/$t.diff"; then
        echo "=== same on $t: ok, $(wc -l < "$OUT/$t.told") lines"
    else
        echo "=== same on $t: FAILED"
        sed 's/^/    /' "$OUT/$t.diff" | head -6
        FAILED=1
    fi
done
[ $FAILED -eq 0 ] || exit 1
[ $# -gt 0 ] || PARTS=("every gate")
echo "passed: ${PARTS[*]}$([ ${#SKIPPED[@]} -eq 0 ] || echo ", without what was skipped: ${SKIPPED[*]}")"
