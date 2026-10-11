#!/bin/sh
set -eu
PATH=/usr/bin:/bin
export PATH
fail() {
    printf 'oox-image-verify: %s\n' "$1" >&2
    exit 1
}
if [ "${1-}" = --help ]; then
    printf '%s\n' 'usage: oox-image-verify <image-directory> <trusted-manifest-sha256>' '       oox-image-verify --emit-manifest <image-directory>' '       oox-image-verify --publish-manifest <image-directory>'
    exit 0
fi
[ "$#" -eq 2 ] || fail 'expected image directory and separately trusted manifest digest, or manifest operation and image directory'
operation=verify
if [ "$1" = --emit-manifest ] || [ "$1" = --publish-manifest ]; then
    operation=${1#--}
    image=$2
    expected=
else
    image=$1
    expected=$2
fi
case "$image" in /*) ;; *) image="$PWD/$image" ;; esac
while [ "$image" != / ] && [ "${image%/}" != "$image" ]; do
    image=${image%/}
done
for file in bin/oox bin/oox-native share/native-entry.c share/compiler.ooxbc share/bootstrap-verification.json src/oox-native.oox src/compiler/ooxc.oox src/runtime/native-c.oox src/runtime/json-string-codec.oox; do
    [ ! -L "$image/$file" ] && [ -f "$image/$file" ] || fail 'image contains a non-regular or symlink file'
done
case "$(uname -s)" in Darwin) platform=darwin ;; Linux) platform=linux ;; *) fail 'unsupported platform' ;; esac
case "$(uname -m)" in arm64|aarch64) architecture=arm64 ;; x86_64) architecture=x64 ;; *) fail 'unsupported architecture' ;; esac
root=$(CDPATH= cd -- "$(dirname "$0")" && pwd)
[ ! -L "$root/program" ] && [ -f "$root/program" ] && [ -x "$root/program" ] || fail 'trusted native verifier executable is missing'
native_operation=$operation
case "$operation" in emit-manifest) native_operation=inspect-manifest ;; publish-manifest) native_operation=publish-checked-manifest ;; esac
set -- --resource-profile compiler --config operation "$native_operation" \
    --config manifest manifest.json --config expected "$expected" \
    --config platform "$platform" --config architecture "$architecture" \
    --directory-read image "$image"
for directory in bin share src src/compiler src/runtime; do
    set -- "$@" --directory-read "image/$directory" "$image/$directory"
done
if [ "$operation" = verify ]; then
    [ ! -L "$image/manifest.json" ] && [ -f "$image/manifest.json" ] || fail 'image contains a non-regular or symlink manifest'
    set -- "$@" --source manifest.json "$image/manifest.json"
fi
if [ "$operation" = publish-manifest ]; then
    set -- "$@" --output manifest.json "$image/manifest.json"
fi
exec /usr/bin/env -i "$root/program" "$@" \
    --asset bin/oox "$image/bin/oox" \
    --asset bin/oox-native "$image/bin/oox-native" \
    --asset share/native-entry.c "$image/share/native-entry.c" \
    --asset share/compiler.ooxbc "$image/share/compiler.ooxbc" \
    --source share/bootstrap-verification.json "$image/share/bootstrap-verification.json" \
    --asset src/oox-native.oox "$image/src/oox-native.oox" \
    --asset src/compiler/ooxc.oox "$image/src/compiler/ooxc.oox" \
    --asset src/runtime/native-c.oox "$image/src/runtime/native-c.oox" \
    --asset src/runtime/json-string-codec.oox "$image/src/runtime/json-string-codec.oox"
