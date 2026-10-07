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
            --) application_offset=$((compiler_count + 1)); return ;;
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
case "$command" in run|serve) scan_run_options "$@" ;; esac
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
            --config|--source|--connection-bytes)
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
input_key=compiler.input
[ "$mode" != lower ] || input_key=native.input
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
expected='#define _POSIX_C_SOURCE 200809L'
[ "$mode" != bytecode ] || expected='oox-bytecode 1'
[ "$first" = "$expected" ] || fail 'native compiler returned an invalid output envelope'
}
case "$command" in
    build|run|serve)
        native_stage bytecode "$logical" "$input" "$scratch/program.ooxbc" "$@"
        native_stage lower program.ooxbc "$scratch/program.ooxbc" "$scratch/source.c" "$@"
        ;;
    *) native_stage "$command" "$logical" "$input" "$scratch/source.c" "$@" ;;
esac
case "$command" in
    bytecode|compile|lower) cat "$scratch/source.c" ;;
    build|run|serve)
        run_child /usr/bin/cc -std=c11 -O2 "$scratch/source.c" -o "$scratch/program"
        if [ "$command" = build ]; then
            # Exclusive creation also refuses destinations appearing during compilation.
            mkdir "$output"
            ln "$scratch/program" "$output/program"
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
