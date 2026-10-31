#!/bin/sh
set -eu
PATH=/usr/bin:/bin
export PATH
umask 077

usage() {
    printf '%s\n' 'usage: oox {bytecode|compile|lower} <input> [native grants/options]' '       oox build <source> <new-directory> [native grants/options]' '       oox run <source> [compiler grants/options] [-- application grants/options]' '       oox serve <source> [compiler grants/options] -- --listen <endpoint> <timeout-ms> [application grants]'
}
fail() {
    printf 'oox-native: %s\n' "$1" >&2
    exit 1
}
if [ "${1-}" = --help ]; then
    usage
    exit 0
fi
command=${1-}
case "$command" in
    bytecode|compile|lower|build|run|serve) ;;
    *) usage >&2; exit 64 ;;
esac
[ "$#" -ge 2 ] || { usage >&2; exit 64; }
input=$2
shift 2
logical=${input##*/}
[ -n "$logical" ] || fail 'input must name a file'
case "$input" in
    /*) ;;
    *) input="$PWD/$input" ;;
esac
root=$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)
[ -x "$root/bin/oox-native" ] || fail 'native compiler executable is missing; no Rust fallback'

output=
if [ "$command" = build ]; then
    [ "$#" -ge 1 ] || { usage >&2; exit 64; }
    output=$1
    shift
    case "$output" in
        /*) ;;
        *) output="$PWD/$output" ;;
    esac
    [ ! -e "$output" ] && [ ! -L "$output" ] || fail 'build destination already exists'
    scratch=$(mktemp -d "$(dirname "$output")/.oox-build.XXXXXXXX")
else
    scratch=$(mktemp -d /tmp/oox-native-command.XXXXXXXX)
fi
TMPDIR=$scratch
export TMPDIR
trap 'rm -rf "$scratch"' 0
compiler_count=$#
application_offset=$#
scan_run_options() {
    compiler_count=0
    while [ "$#" -gt 0 ]; do
        case "$1" in
            --)
                [ "$command" != build ] || { usage >&2; exit 64; }
                application_offset=$((compiler_count + 1)); return ;;
            --config|--source)
                [ "$#" -ge 3 ] || { usage >&2; exit 64; }
                compiler_count=$((compiler_count + 3))
                shift 3
                ;;
            --resource-profile)
                [ "$#" -ge 2 ] || { usage >&2; exit 64; }
                compiler_count=$((compiler_count + 2))
                shift 2
                ;;
            *) usage >&2; exit 64 ;;
        esac
    done
}
case "$command" in build|run|serve) scan_run_options "$@" ;; esac
validate_serve_options() {
    skip=$application_offset
    while [ "$skip" -gt 0 ]; do shift; skip=$((skip - 1)); done
    listener=0
    while [ "$#" -gt 0 ]; do
        case "$1" in
            --listen)
                [ "$#" -ge 3 ] || { usage >&2; exit 64; }
                listener=$((listener + 1))
                shift 3
                ;;
                --config|--source|--asset|--output|--output-executable|--directory-new|--source-directory|--connection-bytes|--time-random)
                [ "$#" -ge 3 ] || { usage >&2; exit 64; }
                shift 3
                ;;
            *) fail 'serve application options must be grants; service profile is selected by serve' ;;
        esac
    done
    [ "$listener" -eq 1 ] || fail 'serve requires exactly one explicit --listen grant after --'
}
[ "$command" != serve ] || validate_serve_options "$@"
child=
stop() {
    trap '' HUP INT TERM
    if [ -n "$child" ]; then
        kill "$child" 2>/dev/null || :
        wait "$child" 2>/dev/null || :
    fi
    exit "$1"
}
trap 'stop 129' HUP
trap 'stop 130' INT
trap 'stop 143' TERM
run_child() {
    "$@" &
    child=$!
    if wait "$child"; then
        status=0
    else
        status=$?
    fi
    child=
    return "$status"
}

native_stage() {
mode=$1
stage_logical=$2
stage_input=$3
stage_output=$4
shift 4
# Rotate the retained prefix behind the discarded suffix without eval or splitting.
keep=$compiler_count
drop=$(($# - keep))
if [ "$drop" -gt 0 ]; then
    while [ "$keep" -gt 0 ]; do
        set -- "$@" "$1"
        shift
        keep=$((keep - 1))
    done
    while [ "$drop" -gt 0 ]; do
        shift
        drop=$((drop - 1))
    done
fi
if [ "$mode" = build-bytecode ]; then
    # This stage consumes IR, not the compiler's imported source grants.
    remaining=$#
    while [ "$remaining" -gt 0 ]; do
        case "$1" in
            --source) shift 3; remaining=$((remaining - 3)) ;;
            --config)
                set -- "$@" "$1" "$2" "$3"
                shift 3; remaining=$((remaining - 3)) ;;
            --resource-profile)
                set -- "$@" "$1" "$2"
                shift 2; remaining=$((remaining - 2)) ;;
            *) usage >&2; exit 64 ;;
        esac
    done
    compiler=/usr/bin/cc
    case "$(/usr/bin/uname -s)" in
        Darwin) platform=darwin ;;
        Linux)
            platform=linux
            compiler=$(/usr/bin/env -i /usr/bin/readlink -e /usr/bin/cc) || fail 'system compiler resolution failed'
            case "$compiler" in
                /usr/bin/*) ;;
                *) fail 'resolved compiler must be in /usr/bin' ;;
            esac
            compiler_name=${compiler#/usr/bin/}
            case "$compiler_name" in
                ''|.|..|*[!A-Za-z0-9_.+-]*) fail 'invalid resolved compiler name' ;;
            esac
            [ -f "$compiler" ] && [ ! -L "$compiler" ] && [ -x "$compiler" ] || fail 'resolved compiler must be a regular executable'
            ;;
        *) fail 'unsupported native build platform' ;;
    esac
    set -- "$@" --config build.platform "$platform" \
        --output build.source "$scratch/program.c" \
        --execute build.compiler "$compiler" --execute-directory build.work "$scratch"
fi
input_key=compiler.input
case "$mode" in lower|build-bytecode) input_key=native.input ;; esac
if run_child /usr/bin/env -i "$root/bin/oox-native" \
    --config compiler.mode "$mode" --config "$input_key" "$stage_logical" \
    --source "$stage_logical" "$stage_input" "$@" > "$stage_output"; then
    :
else
    status=$?
    exit "$status"
fi
first=
IFS= read -r first < "$stage_output" || :
if [ "$first" = compiler-error ]; then
    cat "$stage_output" >&2
    exit 1
fi
if [ "$mode" = build-bytecode ]; then
    printf '%s\n' 'native compiler build complete' > "$scratch/expected-receipt"
    /usr/bin/cmp -s "$stage_output" "$scratch/expected-receipt" || fail 'native compiler returned an invalid build acknowledgement; no host build fallback'
    [ -f "$scratch/program" ] && [ ! -L "$scratch/program" ] && [ -x "$scratch/program" ] || fail 'native compiler did not produce an executable'
    return
fi
expected='#define _POSIX_C_SOURCE 200809L'
[ "$mode" != bytecode ] || expected='oox-bytecode 1'
[ "$first" = "$expected" ] || fail 'native compiler returned an invalid output envelope'
}
case "$command" in
    build|run|serve)
        native_stage bytecode "$logical" "$input" "$scratch/program.ooxbc" "$@"
        native_stage build-bytecode program.ooxbc "$scratch/program.ooxbc" "$scratch/build-receipt" "$@"
        ;;
    *) native_stage "$command" "$logical" "$input" "$scratch/source.c" "$@" ;;
esac
case "$command" in
    bytecode|compile|lower) cat "$scratch/source.c" ;;
    build|run|serve)
        if [ "$command" = build ]; then
            run_child /usr/bin/env -i "$root/bin/oox-native" \
                --config compiler.mode create-build-destination --resource-profile compiler \
                --directory-new build.destination "$output" > "$scratch/directory-receipt"
            run_child /usr/bin/env -i "$root/bin/oox-native" \
                --config compiler.mode publish-build-destination --resource-profile compiler \
                --source build.receipt "$scratch/directory-receipt" \
                --directory-read build.destination "$output" \
                --asset build.executable "$scratch/program" \
                --output-executable build.program "$output/program" > "$scratch/publication-receipt"
            printf '%s\n' 'native build publication complete' > "$scratch/expected-publication"
            /usr/bin/cmp -s "$scratch/publication-receipt" "$scratch/expected-publication" || fail 'native compiler returned an invalid publication acknowledgement; no host publication fallback'
        else
            while [ "$application_offset" -gt 0 ]; do
                shift
                application_offset=$((application_offset - 1))
            done
            if [ "$command" = serve ]; then
                run_child /usr/bin/env -i "$scratch/program" --resource-profile service "$@"
            else
                run_child /usr/bin/env -i "$scratch/program" "$@"
            fi
        fi
        ;;
esac
