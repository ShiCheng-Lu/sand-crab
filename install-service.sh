#!/bin/sh
# Installs sand-crab.service into systemd, filling in this user, this repo's path and cargo's path.
# Run as your normal user (NOT with sudo), from anywhere:  sh install-service.sh
set -eu

if [ "$(id -u)" -eq 0 ]; then
    echo "Run this as your normal user, not with sudo: the service runs as you and uses your cargo." >&2
    exit 1
fi

# repo directory = the directory this script lives in
DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)

CARGO="$(command -v cargo || true)"
if [ -z "$CARGO" ]; then
    echo "cargo not found on PATH. Install Rust (https://rustup.rs) or open a new shell and retry." >&2
    exit 1
fi
USER_NAME="$(id -un)"

echo "user:  $USER_NAME"
echo "repo:  $DIR"
echo "cargo: $CARGO"

# fill in the placeholders ('|' as the sed delimiter because the values contain '/')
sed -e "s|@USER@|$USER_NAME|g" \
    -e "s|@DIR@|$DIR|g" \
    -e "s|@CARGO@|$CARGO|g" \
    "$DIR/sand-crab.service" \
    | sudo tee /etc/systemd/system/sand-crab.service > /dev/null

sudo systemctl daemon-reload
sudo systemctl enable sand-crab
sudo systemctl restart sand-crab

echo
echo "Installed and (re)started. Watch the output with:  journalctl -u sand-crab -f"
