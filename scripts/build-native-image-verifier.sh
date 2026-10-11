#!/bin/sh
set -eu
PATH=/usr/bin:/bin
export PATH
umask 077
if [ "$#" -ne 2 ]; then
    printf '%s\n' 'usage: build-native-image-verifier.sh <trusted-native-compiler-image> <new-tool-directory>' >&2
    exit 64
fi
image=$1
destination=$2
case "$image" in /*) ;; *) image="$PWD/$image" ;; esac
case "$destination" in /*) ;; *) destination="$PWD/$destination" ;; esac
[ ! -e "$destination" ] && [ ! -L "$destination" ] || {
    printf '%s\n' 'native image verifier destination must not already exist' >&2
    exit 1
}
root=$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)
for directory in "$image" "$image/bin"; do
    [ -d "$directory" ] && [ ! -L "$directory" ] || { printf '%s\n' 'trusted native compiler directory is invalid' >&2; exit 1; }
done
[ -f "$image/bin/oox" ] && [ ! -L "$image/bin/oox" ] && [ -x "$image/bin/oox" ] || { printf '%s\n' 'trusted native compiler launcher is missing or invalid' >&2; exit 1; }
"$image/bin/oox" build "$root/runtime/native-image-tool-driver.oox" "$destination" \
    --resource-profile compiler \
    --source native-image-manifest.oox "$root/runtime/native-image-manifest.oox" \
    --source native-bootstrap-evidence.oox "$root/runtime/native-bootstrap-evidence.oox" \
    --source native-image-integrity.oox "$root/runtime/native-image-integrity.oox" \
    --source artifact-digest.oox "$root/runtime/artifact-digest.oox" \
    --source source-path.oox "$root/runtime/source-path.oox" \
    --source json-syntax-parser.oox "$root/runtime/json-syntax-parser.oox" \
    --source json-string-codec.oox "$root/runtime/json-string-codec.oox"
[ -d "$destination" ] && [ ! -L "$destination" ] &&
    [ -f "$destination/program" ] && [ ! -L "$destination/program" ] &&
    [ -s "$destination/program" ] && [ -x "$destination/program" ] || {
    printf '%s\n' 'native verifier build produced an invalid directory or executable' >&2
    exit 1
}
[ ! -e "$destination/oox-image-verify" ] && [ ! -L "$destination/oox-image-verify" ] || {
    printf '%s\n' 'native verifier wrapper destination must not already exist' >&2
    exit 1
}
stage=$(mktemp -d "$destination/.verifier-wrapper.XXXXXXXX")
trap 'rm -rf -- "$stage"' EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
cp "$root/scripts/native-image-verifier-launcher.sh" "$stage/oox-image-verify"
chmod 700 "$stage/oox-image-verify"
# Link into the directory so every existing final entry fails without replacement.
ln "$stage/oox-image-verify" "$destination/" || {
    printf '%s\n' 'native verifier wrapper publication refused' >&2
    exit 1
}
rm -rf -- "$stage"
trap - EXIT INT TERM
printf 'native image verifier built: %s/oox-image-verify\n' "$destination"
