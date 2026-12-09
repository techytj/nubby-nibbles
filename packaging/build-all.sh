#!/usr/bin/env bash
# Build every release package locally with podman (or docker), one clean
# container per target. Results land in dist/.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
engine="$(command -v podman || command -v docker)"
targets=("${@:-deb rpm arch appimage windows}")
for t in ${targets[@]}; do
  case "$t" in
    deb | appimage) image=docker.io/library/ubuntu:22.04 ;;
    rpm | windows) image=registry.fedoraproject.org/fedora:latest ;;
    arch) image=docker.io/library/archlinux:base-devel ;;
    *) echo "unknown target: $t" >&2; exit 1 ;;
  esac
  echo "== $t ($image)"
  "$engine" run --rm -v "$root:/src:z" -w /src "$image" bash packaging/build.sh "$t"
done
ls -l "$root/dist"
