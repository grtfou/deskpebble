#!/bin/zsh
# Memory (and optionally CPU) of DeskPebble including its WebKit helper
# processes, as Activity Monitor would count them.
#
#   scripts/measure-mem.sh                 # find the running "deskpebble"
#   scripts/measure-mem.sh 12345           # a specific pid
#   scripts/measure-mem.sh deskpebble 60   # also average CPU over 60 s
set -euo pipefail

target=${1:-deskpebble}
cpu=${2:-0}

if [[ $target == <-> ]]; then
  pid=$target
else
  pid=$(pgrep -ix "$target" | head -1 || true)
  if [[ -z $pid ]]; then
    echo "no running process named '$target'" >&2
    exit 1
  fi
fi

src=${0:A:h}/memreport.swift
bin=${TMPDIR:-/tmp}/deskpebble-memreport
if [[ ! -x $bin || $src -nt $bin ]]; then
  swiftc -O -swift-version 5 "$src" -o "$bin" 2>/dev/null
fi
exec "$bin" "$pid" "$cpu"
