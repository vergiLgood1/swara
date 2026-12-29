#!/bin/sh
# Quick action bridge for Caelestia Shell / Hyprland.
# Usage: swara-caelestia-toggle.sh <mute|show>
set -eu

command="${1:-mute}"

case "$command" in
    mute)
        swara mute
        ;;
    show)
        swara show
        ;;
    *)
        echo "usage: $0 <mute|show>" >&2
        exit 2
        ;;
esac
