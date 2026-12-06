#!/bin/sh
#
# This script is used to run your program on CodeCrafters
#
# This runs after .codecrafters/compile.sh
#
# Learn more: https://codecrafters.io/program-interface

set -e # Exit on failure

export RUST_BACKTRACE=full
export RUST_LOG=debug

exec /tmp/codecrafters-build-dns-server-rust/release/codecrafters-dns-server "$@"
