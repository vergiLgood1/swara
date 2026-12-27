#!/bin/sh
# Quick action bridge for Caelestia Shell / Hyprland.
# Usage: swara-caelestia-toggle.sh <mute|profile|dsp|show>
set -eu

command="${1:-mute}"

case "$command" in
    mute)
        swara mute
        ;;
    profile)
        swara profile next
        ;;
    dsp)
        status="$(swara status)"
        case "$status" in
            *"dsp: on"*)
                swara dsp off
                ;;
            *)
                swara dsp on
                ;;
        esac
        ;;
    show)
        swara show
        ;;
    *)
        echo "usage: $0 <mute|profile|dsp|show>" >&2
        exit 2
        ;;
esac
