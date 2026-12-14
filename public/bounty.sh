#!/bin/sh
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
# Host transport for the seeded Omega worker. No installation or submission.
# sh bounty.sh [--local RELEASE_DIR] [--codes FILE] [MODE ...]
set -eu
umask 077
usage() {
  echo 'usage: bounty.sh [--local RELEASE_DIR] [--codes FILE] [--hunt | --hunt-cwc SHARD PARTS | --exchange-cwc | --verify FILE | --verify-cwc FILE | --verify-qecc FILE | --hunt-qecc | --verify-gpu | --demo]' >&2
  exit 2
}
local_dir=''
codes=''
while [ "$#" -gt 0 ]; do
  case "$1" in
    --local) [ "$#" -ge 2 ] && [ -d "$2" ] || usage; local_dir="$2"; shift 2 ;;
    --codes) [ "$#" -ge 2 ] && [ -f "$2" ] || usage; codes="$2"; shift 2 ;;
    *) break ;;
  esac
done
case "$(uname -s)-$(uname -m)" in
  Darwin-arm64)
    ARCH=a64macos
    PIN=35099e3233ba3ff07c1a192da23ea778c6224ef23aa6c2c6c38d5701afef0d1e ;;
  Linux-aarch64|Linux-arm64)
    ARCH=a64linux
    MANIFEST=2003_labs_n324_a64.ombn
    PIN=f2a99468cfe426c35d24705d165de0f9db6fad66ed27c1844a37dfc0ab0e6216 ;;
  Linux-x86_64|Linux-amd64)
    ARCH=x86linux
    MANIFEST=2003_labs_n324_x86.ombn
    PIN=163a36272fd100678b974eb531bc2f33a2f460e9bc7a2d99edc4932408667a22 ;;
  *) echo 'Supported hosts are Apple Silicon, Linux ARM64 and Linux x86_64.' >&2; exit 2 ;;
esac
if [ "$#" -eq 0 ]; then
  if [ "$ARCH" = a64macos ]; then set -- --hunt; else set -- --demo; fi
fi
case "$1" in
  --verify|--verify-cwc|--verify-qecc) [ "$#" -eq 2 ] && [ -f "$2" ] || usage ;;
  --hunt-cwc) [ "$#" -eq 3 ] || usage ;;
  --hunt-qecc|--control-qecc|--exchange-cwc|--hunt|--verify-gpu|--control|--control-cwc|--control-exchange) [ "$#" -eq 1 ] || usage ;;
  --demo) [ "$#" -eq 1 ] && [ "$ARCH" != a64macos ] || usage ;;
  *) usage ;;
esac
WORK="$(mktemp -d "${TMPDIR:-/tmp}/omega-bounty.XXXXXX")"
trap 'rm -rf "$WORK"' EXIT
trap 'exit 1' HUP INT TERM
BASE="${OMEGA_BOUNTY_URL:-https://www.drakestapleton.com/bounty/20261214}"
ARCHIVE="bounty-$ARCH.tar.gz"
if [ -n "$local_dir" ]; then
  cp "$local_dir/$ARCHIVE" "$WORK/$ARCHIVE"
else
  curl --proto '=https' -fsS --max-time 30 "$BASE/$ARCHIVE" -o "$WORK/$ARCHIVE"
fi
check_sums() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum -c "$1" >&2
  else
    shasum -a 256 -c "$1" >&2
  fi
}
(
  cd "$WORK"
  printf '%s  %s\n' "$PIN" "$ARCHIVE" > pack.sha256
  check_sums pack.sha256 || exit 4
  tar -xzf "$ARCHIVE"
)
BIN="$WORK/bounty-$ARCH"
case "$1" in
  --verify|--verify-cwc|--verify-qecc) "$BIN" "$1" < "$2"; exit 0 ;;
  --hunt|--control) "$BIN" "$1" < "$WORK/wr_N324_E6794.wit"; exit 0 ;;
  --hunt-qecc|--control-qecc) "$BIN" "$1" < "$WORK/H_252_228_5_GF4.txt"; exit 0 ;;
  --control-exchange) "$BIN" "$1"; exit 0 ;;
  --hunt-cwc|--control-cwc|--exchange-cwc)
    if [ -z "$codes" ]; then
      [ -z "$local_dir" ] || { echo 'Supply --codes FILE for an offline CWC run.' >&2; exit 2; }
      codes="$WORK/a32.12.15.646H"
      curl --proto '=https' -fsS --max-time 30 https://aeb.win.tue.nl/codes/cwc/d12/a32.12.15.646H -o "$codes"
    fi
    "$BIN" "$@" < "$codes"
    exit 0 ;;
  --verify-gpu)
    cd "$WORK/evidence"
    check_sums MANIFEST.sha256
    "$WORK/kernel-$ARCH" --verify-v2 budget.omev2 --no-axioms --require-root 7b31e62dfa34eadd79db4769632613f3113ea16bc36684706c2723b1a736c163
    "$WORK/receipt-$ARCH" verify --in receipt.omzk < MANIFEST.sha256
    echo 'H200 offline receipt verified. The trace binds the manifest. Hardware telemetry is a runner observation.'
    exit 0 ;;
esac
BM_NAME="omega-bounty-ombn01-${ARCH}"
LED_NAME="omega-credit-ledger-${ARCH}"
VER_NAME="ver_2001_labs-${ARCH}"


echo "OMBN01 offline demonstration. Disposable test ledger, no submission or payout." >&2
"$WORK/$BM_NAME" verify "$WORK/$MANIFEST"
WIT_USE="$WORK/wr_N324_E6794.wit"
PUB_SEED="2003000000000000000000000000000000000000000000000000000000002003"
"$WORK/$BM_NAME" settle \
  "$WORK/$MANIFEST" \
  "$WORK/$VER_NAME" \
  "$WORK/shard_324.txt" \
  "$WORK/ref_public.omp" \
  "$WIT_USE" \
  0 \
  "$WORK/ledger.omer" \
  "$PUB_SEED" \
  "$WORK/rcpt.log"
"$WORK/$LED_NAME" verify "$WORK/rcpt.log"

echo ""
echo "Checking replay, verifier, witness and manifest controls" >&2
set +e
# 1. Replay of same witness -> rc=49
"$WORK/$BM_NAME" settle "$WORK/$MANIFEST" "$WORK/$VER_NAME" "$WORK/shard_324.txt" "$WORK/ref_public.omp" "$WIT_USE" 1 "$WORK/ledger.omer" "$PUB_SEED" "$WORK/rcpt_bad.log" >/dev/null 2>&1
RC_REP=$?
# 2. Swapped verifier binary (wrong SHA-256) -> rc=62
"$WORK/$BM_NAME" settle "$WORK/$MANIFEST" "$WORK/$LED_NAME" "$WORK/shard_324.txt" "$WORK/ref_public.omp" "$WIT_USE" 1 "$WORK/ledger.omer" "$PUB_SEED" "$WORK/rcpt_bad.log" >/dev/null 2>&1
RC_VER=$?
# 3. Forged/corrupted witness -> rc=63
printf '++++----\n' > "$WORK/forged.wit"
"$WORK/$BM_NAME" settle "$WORK/$MANIFEST" "$WORK/$VER_NAME" "$WORK/shard_324.txt" "$WORK/ref_public.omp" "$WORK/forged.wit" 1 "$WORK/ledger.omer" "$PUB_SEED" "$WORK/rcpt_bad.log" >/dev/null 2>&1
RC_WIT=$?
# 4. Changed manifest byte -> rc=61
cp "$WORK/$MANIFEST" "$WORK/bad.ombn"
printf '\377' | dd of="$WORK/bad.ombn" bs=1 seek=100 count=1 conv=notrunc 2>/dev/null
"$WORK/$BM_NAME" verify "$WORK/bad.ombn" >/dev/null 2>&1
RC_TMP=$?
set -e
test "$RC_REP" -eq 49
test "$RC_VER" -eq 62
test "$RC_WIT" -eq 63
test "$RC_TMP" -eq 61
echo "PUBLIC_BOUNTY_DEMO_PASS replay=49 swap=62 garbage=63 changed=61"
