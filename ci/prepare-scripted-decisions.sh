#!/usr/bin/env bash
set -euo pipefail
root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
cd "$root"
sdk=${DH_SCRIPTED_SDK_DIR:-../guest-sdk-fixture}
out=${DECISION_FIXTURE_OUT:-target/scripted-decisions-fixture}
[[ "$sdk" = /* ]] || sdk="$root/$sdk"
[[ "$out" = /* ]] || out="$root/$out"
sdk=$(cd -- "$sdk" && pwd -P)
[[ $(git -C "$sdk" rev-parse --show-toplevel) == "$sdk" ]] || { echo 'SDK fixture path must be the checkout root' >&2; exit 1; }
revision=$(cat ci/scripted-decisions-guest-sdk.rev)
[[ "$revision" =~ ^[0-9a-f]{40}$ ]] || { echo 'invalid SDK pin' >&2; exit 1; }
[[ $(git -C "$sdk" rev-parse HEAD) == "$revision" ]] || { echo 'SDK fixture revision mismatch' >&2; exit 1; }
source_status=$(git -C "$sdk" status --porcelain --untracked-files=all)
[[ -z "$source_status" ]] || { echo 'SDK fixture source must be clean' >&2; exit 1; }
source_index=$(git -C "$sdk" ls-files -v)
while IFS= read -r indexed; do
  [[ ! "$indexed" =~ ^[a-zS][[:space:]] ]] || {
    echo 'SDK tracked inputs must not use index bypass flags' >&2; exit 1;
  }
done <<< "$source_index"
# Refuse publication targets that mv would interpret as directories or follow.
for artifact in bzImage initramfs.cpio fixture.json; do
  [[ ! -L "$out/$artifact" && ( ! -e "$out/$artifact" || -f "$out/$artifact" ) ]] || {
    echo 'fixture publication target must be an ordinary file or absent' >&2; exit 1;
  }
done
[[ $(uname -m) == x86_64 ]] || { echo 'fixture build requires native x86_64' >&2; exit 1; }
for tool in python3 gcc g++ make ar ld musl-gcc flex bison bc cpio xz depmod curl patch flock nasm sha256sum tar pkg-config; do
  command -v "$tool" >/dev/null || { echo "missing prerequisite: $tool" >&2; exit 1; }
done
pkg-config --exists libelf openssl || { echo 'libelf and OpenSSL development packages required' >&2; exit 1; }
(cd "$sdk" && ./image/build-decision-tree-fixture.sh "$out")
python3 ci/check-scripted-decisions-fixture.py "$out"
