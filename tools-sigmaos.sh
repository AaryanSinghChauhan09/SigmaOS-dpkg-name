#!/usr/bin/env bash
# SigmaOS interconnect hook for SigmaOS-dpkg-name.
set -euo pipefail
cmd="${1:-status}"
case "$cmd" in
  status) echo "dpkg-name: $(command -v dpkg-name || echo 'sigmaos build pending')" ;;
  *) echo "usage: tools-sigmaos.sh {status}" >&2; exit 2 ;;
esac
