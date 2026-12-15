Omega search and proof replays
15 December 2026

Download the launcher once and compare its digest with the released copy.

    curl -fsSL https://www.drakestapleton.com/bounty.sh -o bounty.sh
    shasum -a 256 bounty.sh

Expected SHA-256
5537df473ee5ca737d507506de35a1b0e9260339b171089091bf4a0b84a32cdf

On Apple Silicon, Linux ARM64 or Linux x86-64, verify 157 LABS
comparisons and reproduce every bit string locally.

    sh bounty.sh --verify-labs
    sh bounty.sh --labs-bits > sequences.txt

The verifier regenerates all the signs, recomputes all correlations and
checks the bit file digest and two native arithmetic proofs. The numbers
are comparisons against a dated table. No external acceptance is implied.

To repeat the comparison with the exact reference data, or to search
a shard of three lengths, run the following from a writable directory.

    curl -fsSL https://www.drakestapleton.com/bounty/labs-20261214/witnesses.txt -o witnesses.txt
    sh bounty.sh --check-labs witnesses.txt > checked.txt
    cmp checked.txt sequences.txt
    sh bounty.sh --hunt-labs 36 256 > shard.txt
    sh bounty.sh --check-labs shard.txt > shard-bits.txt

The last two commands should recover the length-548 witness. Use 0 1
for the full search of 540 lengths. Check the exit status. A successful
search may emit an empty file, while --check-labs needs at least one
witness. All indices start at zero. The sequence file gives length, energy
and bits. A 1 denotes +1. The witness file gives length, reference prime,
reference rotation, reference energy, table factor times 10000, candidate
prime, candidate rotation, candidate energy, flip count and positions.

The source data for the search and the independent reference check are
from https://github.com/mdayan8/labs-continuation/tree/8ce7fdcc6cc3d95a085897df198dd866256168fb/data
For offline use, save best_previously_known.tsv as previous.tsv and
legendre_baseline.tsv as legendre.tsv. Add --local DIR --tables TABLE_DIR
before the mode, using the correct kit from /bounty/labs-20261214/.
Only --local DIR is needed for --verify-labs and --labs-bits.

Check another 14 improvements against six files from the same source.
At length 536 the energy fell from 22,548 to 22,028. Eleven results
improve on the source's own new_records.tsv. The other three improve
the explicit Legendre comparison. No record keeper has been contacted.

    sh bounty.sh --verify-steps
    sh bounty.sh --hunt-steps 75 488 > part.txt
    sh bounty.sh --check-steps part.txt

The first command verifies all fourteen sequences and both comparisons
for each. The example shard starts at length 525 and finds eleven of
them. Use --hunt-steps without numbers for the full run. A clean miss
has empty stdout. Check the exit status. An input file for --check-steps
needs one or more rows in strictly increasing length order. Each row has
the length, original energy, new energy and all the signs as binary digits.
Use 1 for positive and 0 for negative.

The files steps-gains.txt and steps-summary.txt under /bounty/20261214/
give the exact sequences and comparisons. Offline checks use --local DIR
before the mode with the host archive and steps.tar.gz from that folder.
The steps archive has SHA-256
2e89f115de742f10d0bafe5ee9b817a8d41e1f9faf2641a4fa2bc145f79997e4.

Reproduce the decision to hold two weight edits.

    sh bounty.sh --verify-rsi

The edits passed 244 development windows. On a further 141 windows
both broke previously correct predictions. Look for TRANSFER_FAIL and
zero promotions. RSI_REPLAY_PASS means you reproduced that decision.
The worker rebuilds the score and margin proof, checks five native
proofs and the bound recurrence, then reconstructs the timing proof
from a simulated circuit run. It needs no weights, account or GPU.

For an offline replay put rsi.tar.gz next to your architecture's bounty
kit from /bounty/20261214/ and use --local DIR before --verify-rsi.
Expected SHA-256 of rsi.tar.gz
de8ee51441abe9ca2d9cefb6be70323beb1d95dab110f53e545eaeba33cc0979

Run the H200 evidence check.

    sh bounty.sh --verify-gpu

This checks the file manifest, a proof of the budget calculation, and a
Goldilocks trace bound to the manifest. The archived runner recorded 20
kernel checks passing on one H200 with no new Xids. There is no live
model call, GPU order or account requirement.

Check both reservations and the final cost of each job.

    sh bounty.sh --verify-settlements

The first H200 completed the kernel checks. The second timed out while
downloading the model and returned status 124 before inference. Both
proof pairs verify. Amounts in the output are replayed US cent estimates.
The receipts do not verify the provider bill or independently attest
the hardware. For an offline check put settlements.tar.gz and the
matching bounty kit in one directory and use --local DIR before the
mode. The data archive is under /bounty/20261214/. Its SHA-256 is
32f1317b3cdc7df6c2ef06f3bbe25afb3717a76bd6a239cc44cb97be0539ab17.

Check the OMZG01 packets and both settlements in one step.

    sh bounty.sh --verify-packets

Look for two OMZG01_SETTLEMENT_VERIFIED lines, then worker exits 0 and
124. The command checks five native proofs, two original traces and two
additional traces tied to the archived outcomes. It works offline with
the regular platform kit and packets.tar.gz together in one directory.

    sh bounty.sh --local bounty/20261214 --verify-packets

The packet package includes the two settlement replays. Its SHA-256 is
63971d1ad3635bc69ea85b4ab9a093c577f0b4879d52e555bd172dc9734576c6.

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

For the H200 and original searches, save the archive from /bounty/20261214/
and pass --local DIR before the mode. For offline constant-weight searches
also pass --codes FILE with the original words from
https://aeb.win.tue.nl/codes/cwc/d12/a32.12.15.646H

The extended check searches for a larger constant-weight code after
removing up to twelve of the 646 words. On this code the full search
found no improvement. A larger change or another code could do better.

    sh bounty.sh --verify-cover
    sh bounty.sh --index-cwc > index.bin
    sh bounty.sh --index index.bin --cover-cwc 12 0 1 > proposal

The first command checks arithmetic and small examples. The second scans
all 565,722,720 weight-15 words and saves the 2,091,282 eligible candidates.
The third performs the search and can take several minutes. For one shard
use 12 0 256. Every shard needs the full index. Without --index the worker
rebuilds the index in its temporary directory. Always check the exit code.
For an offline run use --local DIR --codes FILE before the mode, with a
kit from /bounty/cover-20261214/ and the original words linked above.
The expected SHA-256 of index.bin is
7ced533baf540519535067c2b85d607a99a8788a0c7da6403e3a3af631b864a0.

Read the dated results at /bounty/status.json.
