#!/bin/sh
# These are startup/process checks in a virtual display, not interactive desktop tests.
set -eu
export LIBGL_ALWAYS_SOFTWARE=1
export XDG_RUNTIME_DIR=/tmp/fec-xdg
export WINEPREFIX=/tmp/fec-wine
mkdir -p "$XDG_RUNTIME_DIR"
chmod 700 "$XDG_RUNTIME_DIR"
/usr/lib/wine/wine64 --version > /output/wine-version.txt
cat /etc/os-release > /output/smoke-os.txt
# Initialize and test the 64-bit CLI without a display: Wine's graphical
# bootstrap can fail under Rosetta even when the 64-bit executable works.
env -u DISPLAY -u WAYLAND_DISPLAY python3 /work/fec-rs/scripts/distribution/check_platforms.py --windows-smoke > /output/platform-checks.log 2>&1
set +e
timeout --signal=TERM 10s /output/linux/fec-libre-gui > /output/linux-gui.log 2>&1
linux_code=$?
timeout --signal=TERM 20s /usr/lib/wine/wine64 /output/windows/fec-libre-gui.exe > /output/windows-gui.log 2>&1
windows_code=$?
set -e
printf 'Linux startup process exit: %s\nWindows/Wine startup process exit: %s\n' "$linux_code" "$windows_code" > /output/gui-smoke.txt
# 124 means the app stayed alive until the test deliberately stopped it.
[ "$linux_code" -eq 124 ]
[ "$windows_code" -eq 124 ]
