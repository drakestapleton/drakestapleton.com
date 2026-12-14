Omega search and proof replays
14 December 2026

Download the launcher once and compare its digest with the released copy.

    curl -fsSL https://www.drakestapleton.com/bounty.sh -o bounty.sh
    shasum -a 256 bounty.sh

Expected SHA-256
59a7aa3e8c6861003ae49be243577b78a975eedff9b408e3407489acefe63ce8

Run the H200 evidence check on Apple Silicon, Linux ARM64 or Linux x86-64.

    sh bounty.sh --verify-gpu

This checks the file manifest, a proof of the budget calculation, and a
Goldilocks trace bound to the manifest. The archived runner recorded 20
kernel checks passing on one H200 with no new Xids. There is no live
model call, GPU order or account requirement.

Run any one search. Diagnostics go to stderr. Only a stricter witness goes
to stdout. An empty output file after exit status 0 means this finite
search found no improvement.

    sh bounty.sh --hunt > labs.wit
    sh bounty.sh --hunt-cwc 0 256 > words.16
    sh bounty.sh --exchange-cwc > exchange.16
    sh bounty.sh --hunt-qecc > quantum.txt

The second command searches shard zero of 256. Use 0 1 for the complete
one-word exchange run. The third considers up to six removals and can
take several minutes. The fourth tests the pure subcodes obtained by
dropping one GF(4) check from the published 252-qubit matrix.

    sh bounty.sh --verify labs.wit
    sh bounty.sh --verify-cwc words.16
    sh bounty.sh --verify-qecc quantum.txt

Use the verification commands only with a nonempty candidate. They check
mathematical properties locally. No results are uploaded and no rewards
are issued. Check current tables before claiming a record.

For repeated runs, save the appropriate archive from /bounty/20261214/
and pass --local DIR before the mode. For offline constant-weight searches
also pass --codes FILE with the original words from
https://aeb.win.tue.nl/codes/cwc/d12/a32.12.15.646H

Read the dated results at /bounty/status.json.
