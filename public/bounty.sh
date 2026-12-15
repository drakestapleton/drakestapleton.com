#!/bin/sh
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
# Host transport for the seeded Omega worker. No installation or submission.
# sh bounty.sh [--local RELEASE_DIR] [--codes FILE] [--index FILE] [--tables DIR] [MODE ...]
set -eu
umask 077
usage() {
  echo 'usage: bounty.sh [--local RELEASE_DIR] [--codes FILE] [--index FILE] [--tables DIR] [--verify-labs | --labs-bits | --hunt-labs SHARD PARTS | --check-labs FILE | --hunt | --hunt-cwc SHARD PARTS | --exchange-cwc | --verify-cover | --index-cwc | --cover-cwc RADIUS SHARD PARTS | --verify FILE | --verify-cwc FILE | --verify-qecc FILE | --hunt-qecc | --verify-gpu | --verify-settlements | --verify-packets | --verify-rsi | --verify-steps | --hunt-steps [SHARD PARTS] | --check-steps FILE | --demo]' >&2
  exit 2
}
local_dir=''
codes=''
index=''
tables=''
while [ "$#" -gt 0 ]; do
  case "$1" in
    --local) [ "$#" -ge 2 ] && [ -d "$2" ] || usage; local_dir="$2"; shift 2 ;;
    --tables) [ "$#" -ge 2 ] && [ -d "$2" ] || usage; tables="$2"; shift 2 ;;
    --index) [ "$#" -ge 2 ] && [ -f "$2" ] || usage; index="$2"; shift 2 ;;
    --codes) [ "$#" -ge 2 ] && [ -f "$2" ] || usage; codes="$2"; shift 2 ;;
    *) break ;;
  esac
done
case "$(uname -s)-$(uname -m)" in
  Darwin-arm64)
    ARCH=a64macos
    COVERPIN=57540b3d1292a30a70bd5db505856d3e387dcd0c29886c6b0e555f3c9f04fb65
    LABPIN=79c6613e3f9c92189bc970fbe96ebb4edd2f42e7595966cd7fd69cd35411f526
    PIN=35099e3233ba3ff07c1a192da23ea778c6224ef23aa6c2c6c38d5701afef0d1e ;;
  Linux-aarch64|Linux-arm64)
    ARCH=a64linux
    COVERPIN=6c1e24f5527ba14adb9263346d853fb744d3df2406cc396c8d5b8379ef14749d
    LABPIN=5f312b836929a1ccfa3fd6d220b2f4a165c008b4b0cd43d2dfae3b50099c44fb
    MANIFEST=2003_labs_n324_a64.ombn
    PIN=f2a99468cfe426c35d24705d165de0f9db6fad66ed27c1844a37dfc0ab0e6216 ;;
  Linux-x86_64|Linux-amd64)
    ARCH=x86linux
    COVERPIN=abcfcf5c936e794a35ff3ffc8aa08ad08380ff0c8b8ea778fb3f4e227c5cf6df
    LABPIN=6c302d79e5819a0e0e0a66c9c4f8c612034b9cef2bf05113605283328909c180
    MANIFEST=2003_labs_n324_x86.ombn
    PIN=163a36272fd100678b974eb531bc2f33a2f460e9bc7a2d99edc4932408667a22 ;;
  *) echo 'Supported hosts are Apple Silicon, Linux ARM64 and Linux x86_64.' >&2; exit 2 ;;
esac
if [ "$#" -eq 0 ]; then
  if [ "$ARCH" = a64macos ]; then set -- --hunt; else set -- --demo; fi
fi
case "$1" in
  --verify|--verify-cwc|--verify-qecc|--check-labs|--check-steps) [ "$#" -eq 2 ] && [ -f "$2" ] || usage ;;
  --cover-cwc)
    [ "$#" -eq 4 ] || usage
    case "$2" in [1-9]|10|11|12) ;; *) usage ;; esac ;;
  --verify-cover|--index-cwc) [ "$#" -eq 1 ] || usage ;;
  --hunt-steps) [ "$#" -eq 1 ] || [ "$#" -eq 3 ] || usage ;;
  --hunt-cwc|--hunt-labs) [ "$#" -eq 3 ] || usage ;;
  --verify-labs|--labs-bits|--hunt-qecc|--control-qecc|--exchange-cwc|--hunt|--verify-gpu|--verify-settlements|--verify-packets|--verify-rsi|--verify-steps|--control|--control-cwc|--control-exchange) [ "$#" -eq 1 ] || usage ;;
  --demo) [ "$#" -eq 1 ] && [ "$ARCH" != a64macos ] || usage ;;
  *) usage ;;
esac
[ -z "$index" ] || [ "$1" = --cover-cwc ] || usage
WORK="$(mktemp -d "${TMPDIR:-/tmp}/omega-bounty.XXXXXX")"
trap 'rm -rf "$WORK"' EXIT
trap 'exit 1' HUP INT TERM
BASE="${OMEGA_BOUNTY_URL:-https://www.drakestapleton.com/bounty/20261214}"
ARCHIVE="bounty-$ARCH.tar.gz"
case "$1" in
  --verify-cover|--index-cwc|--cover-cwc)
    BASE="${OMEGA_COVER_URL:-https://www.drakestapleton.com/bounty/cover-20261214}"
    ARCHIVE="cover-$ARCH.tar.gz"
    PIN="$COVERPIN" ;;
  --verify-labs|--labs-bits|--hunt-labs|--check-labs)
    BASE="${OMEGA_LABS_URL:-https://www.drakestapleton.com/bounty/labs-20261214}"
    ARCHIVE="labs-$ARCH.tar.gz"
    PIN="$LABPIN" ;;
esac
if [ -n "$local_dir" ]; then
  cp "$local_dir/$ARCHIVE" "$WORK/$ARCHIVE"
else
  curl --disable --proto '=https' -fsS --max-time 30 "$BASE/$ARCHIVE" -o "$WORK/$ARCHIVE"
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
# Every candidate is independently recounted against the pinned tables.
# Hold stdout until the whole input and both inequalities check out.
case "$1" in
  --verify-steps|--hunt-steps|--check-steps)
    [ -z "$tables" ] && [ -z "$codes" ] || usage
    DATA=steps.tar.gz
    if [ -n "$local_dir" ]; then
      cp "$local_dir/$DATA" "$WORK/$DATA"
    else
      curl --disable --proto '=https' -fsS --max-time 60 "$BASE/$DATA" -o "$WORK/$DATA"
    fi
    (
      cd "$WORK"
      printf '%s  %s\n' 2e89f115de742f10d0bafe5ee9b817a8d41e1f9faf2641a4fa2bc145f79997e4 "$DATA" > data.sha256
      check_sums data.sha256 || exit 4
      tar -xzf "$DATA"
      cd steps
      check_sums SHA256SUMS.txt || exit 4
    )
    dir="$WORK/steps"
    case "$1" in
      --hunt-steps)
        if [ "$#" -eq 3 ]; then
          "$dir/walk-$ARCH" --shard "$2" "$3" < "$dir/raw4" > "$dir/output"
        else
          "$dir/walk-$ARCH" < "$dir/raw4" > "$dir/output"
        fi
        [ -s "$dir/output" ] || exit 0 ;;
      --check-steps)
        head -c 786432 < "$2" > "$dir/output" ;;
      --verify-steps)
        "$dir/walk-$ARCH" --control >&2
        cp "$dir/gains.txt" "$dir/output" ;;
    esac
    cd "$dir"
    cat refer output > input
    "./check-$ARCH" --summary < input > report
    "./check-$ARCH" --proof < input > columns
    "./store-$ARCH" author columns certificate base >&2
    if [ "$1" = --verify-steps ]; then
      cmp summary.txt report >&2
      cmp Steps.evp columns >&2
      cmp Steps.omev2 certificate >&2
      "$WORK/kernel-$ARCH" --verify-v2 certificate --no-axioms --require-root 767fec584ef32573add7d9a933c51c51fcd69e9b9cd57a29297faa10d8384b9f >&2
    else
      "$WORK/kernel-$ARCH" --verify-v2 certificate --no-axioms >&2
    fi
    if [ "$1" = --hunt-steps ]; then cat output; else cat report; fi
    exit 0 ;;
esac
# Reconstruct the hold from the public rounded rows. No private weights.
case "$1" in
  --verify-rsi)
    DATA=rsi.tar.gz
    if [ -n "$local_dir" ]; then
      cp "$local_dir/$DATA" "$WORK/$DATA"
    else
      curl --disable --proto '=https' -fsS --max-time 60 "$BASE/$DATA" -o "$WORK/$DATA"
    fi
    cd "$WORK"
    printf '%s  %s\n' de8ee51441abe9ca2d9cefb6be70323beb1d95dab110f53e545eaeba33cc0979 "$DATA" > data.sha256
    check_sums data.sha256 || exit 4
    tar -xzf "$DATA"
    cd rsi
    check_sums SHA256SUMS.txt || exit 4
    kernel="$WORK/kernel-$ARCH"
    "$kernel" --verify-v2 Cycle.omev2 --no-axioms --require-root 9c7b1d5454dc729812b42eefdde0bf93a2c7da7db0155d864d908d41ebdbd7d4 >&2
    "$kernel" --verify-v2 Development.omev2 --no-axioms --require-root b6f5fec61f9161fd1a5263eac069b0caeae5dbad464094c7c8aadb7dda44a51d >&2
    "$kernel" --verify-v2 Counter.omev2 --no-axioms --require-root 98ef37feb05acf4e6248873638348129365250b6df78fc09436892ea3513d8f2 >&2
    "./qrow-$ARCH" < pair.in > dev
    rc=0
    "./qtravel-$ARCH" < series.in > fresh || rc=$?
    [ "$rc" = 76 ] || exit 4
    grep '^TRIAL' dev > score.in
    grep -E '^(TRIAL|SERIES)' fresh >> score.in
    for mode in REPORT NATIVE ROWS; do
      { echo "$mode"; cat score.in; } | "./qscore-$ARCH" > "$mode"
    done
    cmp REPORT report.tsv
    for part in DEV FRESH; do
      src=dev
      if [ "$part" = FRESH ]; then src=fresh; fi
      grep -E '^(BIND|TRIAL)' "$src" > input
      for mode in TABLE PROOF; do
        { printf '%s\t%s\n' "$mode" "$part"; cat input "$part.txt"; } | "./qgaps-$ARCH" > "$part.$mode"
      done
      cmp "$part.TABLE" "$part.tsv"
    done
    cat NATIVE ROWS DEV.PROOF FRESH.PROOF > All.evp
    check_sums all.sha256 || exit 4
    "./store-$ARCH" author All.evp All.raw policy.omev2 >&2
    cmp All.raw All.omev2
    "$kernel" --verify-v2 All.raw --no-axioms --require-root ed841533db8ceba8c3d1239d3e15715ed9a20edb84f1ff12370cd6e204658de7 >&2
    "./rwreceipt-$ARCH" verify --in all.omzk < All.raw >&2
    "./rwframe-$ARCH" < All.raw > statement
    cat statement all.omzk > direct.frame
    { head -c 128 All.raw; cat All.raw all.omzk; } > replay.pair
    check_sums packet.sha256 || exit 4
    slab=$(wc -c < All.raw | tr -d ' ')
    total=$(wc -c < replay.pair | tr -d ' ')
    printf 'P %s %s\n' "$slab" "$total" | "./rwbound-$ARCH" > bound
    for m in T P; do
      { printf '%s ' "$m"; cat rates wide.log; } | "./rwrate-$ARCH" > "timing.$m"
    done
    cmp timing.T clock.T
    cat bound timing.P > Relay.evp
    "./store-$ARCH" author Relay.evp Relay.raw base >&2
    cmp Relay.raw Relay.omev2
    "$kernel" --verify-v2 Relay.raw --no-axioms --require-root 52a74cca4c7eab9dc6fc80abbac74b4e109df12e86a1cdf786c6d2b3360ad300 >&2
    echo 'EXP-RSI-004  Checked public rows, failed transfer, zero promotions'
    cat REPORT
    echo 'ECP5 dry run  Checked arithmetic for recorded cycles and placement'
    cat timing.T
    echo 'RSI_REPLAY_PASS'
    exit 0 ;;
esac
# CWC transport. A worker can produce a reusable catalog, check the
# arithmetic and controls, or consume the pinned catalog on descriptor 3.
case "$1" in
  --verify-cover|--index-cwc|--cover-cwc)
    if [ -z "$codes" ]; then
      [ -z "$local_dir" ] || { echo 'Supply --codes FILE for an offline CWC run.' >&2; exit 2; }
      codes="$WORK/a32.12.15.646H"
      curl --disable --proto '=https' -fsS --max-time 30 https://aeb.win.tue.nl/codes/cwc/d12/a32.12.15.646H -o "$codes"
    fi
    (
      cd "$WORK"
      "./prove-$ARCH" < index.txt > Cover.evp
      printf '%s  Cover.evp\n' f172d0cb39c29a5811c62bce37a9dc168fbacc3d04220f185f182560b1b04277 > columns.sha256
      check_sums columns.sha256
      "./kernel-$ARCH" --verify-v2 Cover.omev2 --no-axioms --require-root 6f0dfbb0dffb99e84f8f88f07ce3cf45fa47b75ab2f72276ae4e602c0e262238 >&2
    )
    if [ "$1" = --verify-cover ]; then
      "$WORK/index-$ARCH" --control < "$codes"
      "$WORK/search-$ARCH" --control < "$codes"
      echo 'Catalog totals and controls verified. Use --cover-cwc for an actual search.'
      exit 0
    fi
    if [ -z "$index" ]; then
      index="$WORK/index.bin"
      "$WORK/index-$ARCH" --index < "$codes" > "$index" 2> "$WORK/observed.txt"
      cmp "$WORK/observed.txt" "$WORK/index.txt" >&2
      (
        cd "$WORK"
        printf '%s  index.bin\n' 7ced533baf540519535067c2b85d607a99a8788a0c7da6403e3a3af631b864a0 > index.sha256
        check_sums index.sha256
      )
    fi
    if [ "$1" = --index-cwc ]; then
      cat "$index"
    else
      "$WORK/search-$ARCH" --search "$2" "$3" "$4" < "$codes" 3< "$index"
    fi
    exit 0 ;;
esac
# Fixed witnesses travel with the two arithmetic proofs. External rows
# require both source hashes before the native checker emits any bits.
case "$1" in
  --verify-labs|--labs-bits)
    "$WORK/verify-$ARCH" --bits < "$WORK/witnesses.txt" > "$WORK/sequences.txt" 2> "$WORK/checked"
    (
      cd "$WORK"
      printf '%s  sequences.txt\n' 8d841b68bd71a9016ebf9d1cdcbe3dbc1aae6407978d1ae41fe231fd740195bb > bits.sha256
      check_sums bits.sha256
    )
    "$WORK/kernel-$ARCH" --verify-v2 "$WORK/energy.omev2" --no-axioms --require-root 63ca5101aea3975800e9cadc7c3d546ba94f325fb58180bb2da92825612ef266 >&2
    "$WORK/kernel-$ARCH" --verify-v2 "$WORK/merit.omev2" --no-axioms --require-root e6260cacda0a2c6f3e1bf2b9eac4e414f707d566c840ff36d9f96e31d827d27a >&2
    tail -n 1 "$WORK/checked" >&2
    if [ "$1" = --labs-bits ]; then cat "$WORK/sequences.txt"; else
      echo 'LABS verified against the bundled comparison values. Use --check-labs with the witnesses for a source-table replay.'
    fi
    exit 0 ;;
  --check-labs|--hunt-labs)
    if [ -n "$tables" ]; then
      cp "$tables/previous.tsv" "$WORK/previous.tsv"
      cp "$tables/legendre.tsv" "$WORK/legendre.tsv"
    else
      [ -z "$local_dir" ] || { echo 'Supply --tables DIR for offline reference checks.' >&2; exit 2; }
      SOURCE=https://raw.githubusercontent.com/mdayan8/labs-continuation/8ce7fdcc6cc3d95a085897df198dd866256168fb/data
      curl --disable --proto '=https' -fsS --max-time 45 "$SOURCE/legendre_baseline.tsv" -o "$WORK/legendre.tsv"
      curl --disable --proto '=https' -fsS --max-time 45 "$SOURCE/best_previously_known.tsv" -o "$WORK/previous.tsv"
    fi
    (
      cd "$WORK"
      printf '%s  previous.tsv\n' fecc04c94227f4e4728cf3d2236fd30d15a5628d4cfbedba1a237f249100df09 > refs.sha256
      printf '%s  legendre.tsv\n' e69282546a92cd5d0dfb459d075884f4afdb362c8d91e0016c8a91160703efdf >> refs.sha256
      check_sums refs.sha256 || exit 4
      cat previous.tsv legendre.tsv > input
    )
    if [ "$1" = --hunt-labs ]; then
      "$WORK/search-$ARCH" --shard "$2" "$3" < "$WORK/legendre.tsv" >> "$WORK/input"
      "$WORK/verify-$ARCH" --collect < "$WORK/input" > "$WORK/verified"
    else
      # Read at most the verifier capacity. A file this large is invalid.
      head -c 786432 < "$2" >> "$WORK/input"
      "$WORK/verify-$ARCH" --against < "$WORK/input" > "$WORK/verified"
    fi
    cat "$WORK/verified"
    exit 0 ;;
esac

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
      curl --disable --proto '=https' -fsS --max-time 30 https://aeb.win.tue.nl/codes/cwc/d12/a32.12.15.646H -o "$codes"
    fi
    "$BIN" "$@" < "$codes"
    exit 0 ;;
  --verify-settlements|--verify-packets)
    DATA=settlements.tar.gz
    SUM=32f1317b3cdc7df6c2ef06f3bbe25afb3717a76bd6a239cc44cb97be0539ab17
    if [ "$1" = --verify-packets ]; then
      DATA=packets.tar.gz
      SUM=63971d1ad3635bc69ea85b4ab9a093c577f0b4879d52e555bd172dc9734576c6
    fi
    if [ -n "$local_dir" ]; then
      cp "$local_dir/$DATA" "$WORK/$DATA"
    else
      curl --disable --proto '=https' -fsS --max-time 30 "$BASE/$DATA" -o "$WORK/$DATA"
    fi
    cd "$WORK"
    printf '%s  %s\n' "$SUM" "$DATA" > data.sha256
    check_sums data.sha256 || exit 4
    tar -xzf "$DATA"
    cd settlements
    check_sums SHA256SUMS.txt || exit 4
    "$WORK/kernel-$ARCH" --verify-v2 a/Admission.omev2 --no-axioms --require-root 675e5232e49a4eff2d118c77a619abfdd4d14c0dbe91a40f168c467b64113fd3
    "$WORK/kernel-$ARCH" --verify-v2 a/Settlement.omev2 --no-axioms --require-root 2648e87bae5b93d8039abd2e193e6ad77556a89ffd02f5632ea4c7ccfb932130
    "$WORK/receipt-$ARCH" verify --in a/Settlement.omzk < a/Settlement.omev2
    "$WORK/kernel-$ARCH" --verify-v2 b/Admission.omev2 --no-axioms --require-root 9fdc1e26d3b65a48c6ce9c103c73f45689f029b5a545b13e4340228c4b45d031
    "$WORK/kernel-$ARCH" --verify-v2 b/Settlement.omev2 --no-axioms --require-root c0d6ecd3f163e34c53ef6eb7db6e15a505a4402393d08517eb06def17877d370
    "$WORK/receipt-$ARCH" verify --in b/Settlement.omzk < b/Settlement.omev2
    if [ "$1" = --verify-packets ]; then
      "$WORK/kernel-$ARCH" --verify-v2 Packet.omev2 --no-axioms --require-root 44c8da89bcee4cf300331165dd2cfb88e9e121cbcd98b40585f4f2566cbf5e0f
      for job in a b; do
        { printf V; cat "$job/Settlement.omzg" "$job/outcome.tsv"; } | "./packet-$ARCH"
      done
    fi
    echo 'A  H200 kernel qualification'
    head -n 2 a/outcome.tsv
    echo 'B  122B download timeout before inference'
    head -n 2 b/outcome.tsv
    echo 'Both archived settlements verified. Mode 0 replays modeled US cents, with no provider access or invoice verification.'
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
