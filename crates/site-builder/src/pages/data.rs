#![allow(dead_code)]

pub const WORK_ORDER: &[&str] = &[
    "atlas-symphony", "atlas-harness", "mobdev-panel-arena", "defiantmob", "beltbrain",
    "dhg-hive", "foundations-2025", "aien", "aegis", "research",
];

pub struct EvidenceClassDef {
    pub key: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub trust_level: &'static str,
}

pub const EVIDENCE_CLASSES: &[EvidenceClassDef] = &[
    EvidenceClassDef {
        key: "PUBLIC REPRODUCTION", label: "Public Reproduction",
        description: "Independently runnable code artifacts with open reproduction harnesses, fixed random seeds, and machine-verifiable receipts.",
        trust_level: "Highest (Empirically Reproducible by Third Parties)",
    },
    EvidenceClassDef {
        key: "PUBLIC SOURCE", label: "Public Source",
        description: "Publicly visible git repository source code, commit histories, PR reviews, and automated CI test runs.",
        trust_level: "High (Inspectable in Public Repositories)",
    },
    EvidenceClassDef {
        key: "PUBLICATION", label: "Publication",
        description: "Formal research manuscripts, architectural specifications, and published systems evaluation papers.",
        trust_level: "High (Peer-Reviewable Methodology)",
    },
    EvidenceClassDef {
        key: "PRIVATE AUDIT RECORD", label: "Private Audit Record",
        description: "Structured forensic audit packages, frozen evaluation test suites, and internal test logs preserved from private development runs.",
        trust_level: "Moderate (Internally Documented with Audit Package)",
    },
    EvidenceClassDef {
        key: "HISTORICAL RECORD", label: "Historical Record",
        description: "Archived workstation commit trees, migration ledgers, timeline records, and conversation history exports.",
        trust_level: "Contextual (Reconstructed Historical Evidence)",
    },
    EvidenceClassDef {
        key: "SELF-REPORTED", label: "Self-Reported",
        description: "First-person narrative accounts, architectural intent statements, and operational reflections.",
        trust_level: "Foundational (Personal Narrative and Primary Experience)",
    },
];

pub struct ClaimRecord {
    pub id: &'static str,
    pub short_claim: &'static str,
    pub full_wording: &'static str,
    pub category: &'static str,
    pub date_or_period: &'static str,
    pub evidence_class: &'static str,
    pub public_status: &'static str,
    pub source_url: &'static str,
    pub verification_date: &'static str,
    pub status: &'static str,
    pub repro_cmd: Option<&'static str>,
    pub artifact_hash: Option<&'static str>,
}

pub const CLAIM_CATEGORIES: &[&str] = &[
    "Inference & Branching", "Memory & KV Cache", "Security Architecture",
    "Autonomous Multi-Agent", "Hardware Evaluation", "Operational History",
];

pub const CLAIMS: &[ClaimRecord] = &[
    ClaimRecord {
        id: "claim-branching-fork-gb10", short_claim: "3.696 µs Zero-Copy Sequence Branching & 500.0x KV Reduction on GB10 VFIO",
        full_wording: "Superseded historical receipt gb10_canonical_1789907893_4d762 via gb10_canonical_vfio_20261211 (benchmarks-mv commit c8dd81ad, 100% pure seeded OM-2 over Zero-nvidia.ko VFIO, FULL_WORKLOAD_GPU_PASS, XID_DELTA=0). Spawning 500 branches from a 32,768-token prefix measures 3.696 µs p50 fork latency using 704.00 MiB across 2,048 shared BF16 blocks vs 352,000 MiB naive (500.0x memory reduction), plus live 32K paged-KV GPU decode at 65.43 tok/s across 16 forked branches.",
        category: "Inference & Branching", date_or_period: "2026-12-11", evidence_class: "PUBLIC REPRODUCTION", public_status: "PUBLIC",
        source_url: "https://interplane.io/drakestapleton/benchmarks-mv", verification_date: "2026-12-11", status: "VERIFIED",
        repro_cmd: Some("cd benchmarks/artifacts/gb10_canonical_vfio_20261211 && sha256sum -c SHA256SUMS"), artifact_hash: Some("sha256:6e6001da2106d4757498752a021df6c2bdc332c650aae4bae6b0c004dcf14933"),
    },
    ClaimRecord {
        id: "claim-continuous-batching-gb10", short_claim: "750.94 tokens/sec Pure OM-2 VFIO Continuous Batching Peak on TinyLlama-1.1B",
        full_wording: "Superseded historical 553.14 tok/s receipt with gb10_canonical_vfio_20261211 (benchmarks-mv commit c8dd81ad, pure seeded OM-2 over Zero-nvidia.ko VFIO, verbatim TinyLlama-1.1B-Chat-v1.0 BF16 weights SHA-256 6e6001da..., FULL_WORKLOAD_GPU_PASS, XID_DELTA=0). Continuous batching reaches 750.94 tok/s at C=64 (1.36x over historical 553.14 tok/s) with CPU FP32 parity top1=3681 PASS and lm_head corruption negative control PASS.",
        category: "Inference & Branching", date_or_period: "2026-12-11", evidence_class: "PUBLIC REPRODUCTION", public_status: "PUBLIC",
        source_url: "https://interplane.io/drakestapleton/benchmarks-mv", verification_date: "2026-12-11", status: "VERIFIED",
        repro_cmd: Some("cd benchmarks/artifacts/gb10_canonical_vfio_20261211 && sha256sum -c SHA256SUMS"), artifact_hash: Some("sha256:5e01c119c4424e056171dcadefa570c32ff2781bed2d3ee1e1846d4242eaf9c6"),
    },
    ClaimRecord {
        id: "claim-cold-fork-latency", short_claim: "20.272 µs Cold Fork & 82.037 ms Full 22-Layer GPU First-Token Decode",
        full_wording: "Under gb10_canonical_vfio_20261211 (benchmarks-mv commit c8dd81ad, pure seeded OM-2 VFIO, XID_DELTA=0), cold fork plus 1 copy-on-write page allocation from a 32,768-token shared prefix executes in 20.272 µs, and true end-to-end 22-layer GPU first-token decode completes in 82.037 ms (3.39x faster than copying 704 MiB alone).",
        category: "Inference & Branching", date_or_period: "2026-12-11", evidence_class: "PUBLIC REPRODUCTION", public_status: "PUBLIC",
        source_url: "https://interplane.io/drakestapleton/benchmarks-mv", verification_date: "2026-12-11", status: "VERIFIED",
        repro_cmd: Some("cd benchmarks/artifacts/gb10_canonical_vfio_20261211 && sha256sum -c SHA256SUMS"), artifact_hash: Some("sha256:6e6001da2106d4757498752a021df6c2bdc332c650aae4bae6b0c004dcf14933"),
    },
    ClaimRecord {
        id: "claim-cow-mutation-latency", short_claim: "320 ns Copy-on-Write Page Mutation on GB10 Unified Memory",
        full_wording: "Measured under gb10_canonical_vfio_20261211 (benchmarks-mv commit c8dd81ad, pure seeded OM-2 VFIO), copy-on-write page mutation during 32K branch divergence executes in 320 ns while preserving parent and forked BF16 KV parity (top1=3681 PASS).",
        category: "Memory & KV Cache", date_or_period: "2026-12-11", evidence_class: "PUBLIC REPRODUCTION", public_status: "PUBLIC",
        source_url: "https://interplane.io/drakestapleton/benchmarks-mv", verification_date: "2026-12-11", status: "VERIFIED",
        repro_cmd: Some("cd benchmarks/artifacts/gb10_canonical_vfio_20261211 && sha256sum -c SHA256SUMS"), artifact_hash: Some("sha256:6e6001da2106d4757498752a021df6c2bdc332c650aae4bae6b0c004dcf14933"),
    },
    ClaimRecord {
        id: "claim-kv-pool-allocation", short_claim: "134M Blocks/Sec KV Allocation Throughput",
        full_wording: "Pure Rust paged memory pool manager achieves 134,338,182 block allocations per second (7.44 ns per block) and 238,709,061 deallocations per second (4.19 ns per block) using deterministic O(1) bitmapped indexing over pre-allocated unified buffers.",
        category: "Memory & KV Cache", date_or_period: "2026-09-18", evidence_class: "PUBLIC REPRODUCTION", public_status: "PUBLIC",
        source_url: "https://interplane.io/drakestapleton/aien-sovereign-core-mv", verification_date: "2026-09-18", status: "REGENERATING",
        repro_cmd: Some("cd aien-sovereign-core && cargo test -p aien-kv-cache --release"), artifact_hash: Some("sha256:43f3dbf2"),
    },
    ClaimRecord {
        id: "claim-zero-disk-secrets", short_claim: "Dynamic In-Memory Resolution from Hardware TPM 2.0",
        full_wording: "Plaintext secrets, API keys, and private credentials resolve dynamically into volatile process memory from the physical TPM 2.0 security chip (/dev/tpmrm0) on Linux and Secure Enclave / Keychain on Apple Silicon, keeping persistent storage free of plaintext keys.",
        category: "Security Architecture", date_or_period: "2026-09-19", evidence_class: "PUBLIC SOURCE", public_status: "PUBLIC",
        source_url: "https://interplane.io/drakestapleton/aien-sovereign-core-mv", verification_date: "2026-09-20", status: "VERIFIED",
        repro_cmd: Some("cd aien-sovereign-core && cargo test --test test_tier1_feature_coverage test_f17_02_secrets_resolve_via_tpm_vault"), artifact_hash: None,
    },
    ClaimRecord {
        id: "claim-yang-mills-wave10", short_claim: "4D SU(3) Yang-Mills Wave 10 Canyon Tightened to [1.1320, 13] (beta=6.0 & a -> 0 OPEN)",
        full_wording: "In yang commit b297625c (CPU_ONLY), pure seeded OM-2 interval certifiers (bit-exact MacBook == Spark SHA-256) and dual Lean 4 proofs (0 sorry, 0 native_decide, -DwarningAsError=true, mandatory broken-model negative controls) tightened the fixed-spacing 4D SU(3) Yang-Mills analytic canyon from [1.1215, 15] to [1.1320, 13]: UV 1-clique lowered 15 -> 13 and IR 4-link plaquette pushed 1.1215 -> 1.1320. Physical beta = 6.0, the remaining crossover canyon (1.1320, 13), and the Clay Millennium continuum limit (a -> 0) remain strictly and honestly OPEN.",
        category: "Hardware Evaluation", date_or_period: "2026-12-11", evidence_class: "PUBLIC REPRODUCTION", public_status: "PUBLIC",
        source_url: "https://github.com/drakestapleton/yang/blob/main/evidence/wave10_canyon/wave10_canyon_receipt.md", verification_date: "2026-12-11", status: "VERIFIED",
        repro_cmd: Some("cd yang && sh verify.sh"), artifact_hash: Some("sha256:01e3ae3a449bd6bcb4b2ecb3e7b06ef947f821bb7a445473fae454738fef7268"),
    },
    ClaimRecord {
        id: "claim-hardware-matrix", short_claim: "Evidence-Based Multi-Platform Support Matrix",
        full_wording: "AIEN documents explicit verification tiers rather than generic universal support. Physical runtime and benchmarks are verified on NVIDIA DGX Spark Grace Blackwell GB10 (Primary Reference). Apple Silicon macOS and generic Linux x86_64 are validated runtime targets with CI testing. AMD ROCm is architected with HIP bindings pending physical cluster validation.",
        category: "Hardware Evaluation", date_or_period: "2026-09-19", evidence_class: "PUBLIC SOURCE", public_status: "PUBLIC",
        source_url: "https://interplane.io/drakestapleton/aien-sovereign-core-mv", verification_date: "2026-09-20", status: "VERIFIED",
        repro_cmd: None, artifact_hash: None,
    },
    ClaimRecord {
        id: "claim-memory-rss-aegis", short_claim: "4.8 MB Resident Set Size for Native Agent Daemons",
        full_wording: "Standalone native compiled Rust daemons execute in under 10 megabytes of memory footprint: aegis-runtime (formerly openclaw-rs) operates at 4.8 MB RSS, spark-cockpit-rs at 8.6 MB RSS, and cortex-rs at 10.3 MB RSS, compared to 45.3 MB for a minimal Uvicorn route and 3,737 MB for an unquantized Python agent runtime loading PyTorch and LangChain.",
        category: "Autonomous Multi-Agent", date_or_period: "2026-09-19", evidence_class: "PUBLIC REPRODUCTION", public_status: "PUBLIC",
        source_url: "https://interplane.io/drakestapleton/benchmarks-mv", verification_date: "2026-09-19", status: "REGENERATING",
        repro_cmd: Some("cd benchmarks && python3 -m unittest discover -s tests"), artifact_hash: None,
    },
    ClaimRecord {
        id: "claim-axum-latency", short_claim: "3.56 ms p50 TTFB Gateway Latency under Load",
        full_wording: "Native Axum microservices deliver sub-4 ms response times under concurrent load (3.56 ms p50 at 2,056 requests/sec on cortex-rs /api/get, and 4.30 ms p50 at 1,921 requests/sec on spark-cockpit-rs), compared to 38.4 ms at 214 requests/sec on a standard asynchronous Python FastAPI route.",
        category: "Autonomous Multi-Agent", date_or_period: "2026-09-19", evidence_class: "PUBLIC REPRODUCTION", public_status: "PUBLIC",
        source_url: "https://interplane.io/drakestapleton/benchmarks-mv", verification_date: "2026-09-19", status: "REGENERATING",
        repro_cmd: Some("cd benchmarks && python3 -m unittest discover -s tests"), artifact_hash: None,
    },
    ClaimRecord {
        id: "claim-query-vectorization", short_claim: "4.09 ms Query Vectorization via Native ONNX INT8",
        full_wording: "Short query vectorization executes in 4.09 ms using the native ONNX Runtime C-API with INT8 quantization on Grace Blackwell workstation silicon, generating normalized 768-dimensional embeddings for memory indexing.",
        category: "Hardware Evaluation", date_or_period: "2026-09-19", evidence_class: "PUBLIC REPRODUCTION", public_status: "PUBLIC",
        source_url: "https://interplane.io/drakestapleton/benchmarks-mv", verification_date: "2026-09-19", status: "REGENERATING",
        repro_cmd: None, artifact_hash: None,
    },
    ClaimRecord {
        id: "claim-aegis-adapter-eval", short_claim: "59 of 62 Checks Passed in Frozen Project Evaluation",
        full_wording: "The August 20, 2026 AEGIS defender adapter passed 59 of 62 checks (95.2%) in a frozen evaluation suite: 45/45 on tool use, 8/10 on coding, 3/4 on science, and 3/3 on cybersecurity containment actions within authorized estate boundaries.",
        category: "Security Architecture", date_or_period: "2026-08-20", evidence_class: "PRIVATE AUDIT RECORD", public_status: "PRIVATE",
        source_url: "artifacts/aegis-eval-20260820.json", verification_date: "2026-08-20", status: "VERIFIED",
        repro_cmd: None, artifact_hash: None,
    },
    ClaimRecord {
        id: "claim-symphony-first-run", short_claim: "First Documented Symphony Multi-Model Run (July 30, 2026)",
        full_wording: "First documented Atlas Symphony run executed on July 30, 2026, invented and operated by Drake Stapleton. It established bounded work lanes, human operator gates, and coordinated review across Claude, Codex, and Grok with zero unmonitored agent autonomy.",
        category: "Autonomous Multi-Agent", date_or_period: "2026-07-30", evidence_class: "HISTORICAL RECORD", public_status: "PUBLIC",
        source_url: "https://drakestapleton.com/symphony/first", verification_date: "2026-08-01", status: "DOCUMENTED",
        repro_cmd: None, artifact_hash: None,
    },
    ClaimRecord {
        id: "claim-workstation-history", short_claim: "4,701 Workstation Commits Across 94 Project Trees",
        full_wording: "Between April 2025 and August 2026, internal workstation logs document 4,701 commits across 94 project trees, verifying the progression from early ledger accounting and CRM systems to autonomous multi-agent orchestration and compiled cognitive runtimes.",
        category: "Operational History", date_or_period: "Apr 2025 - Aug 2026", evidence_class: "HISTORICAL RECORD", public_status: "PUBLIC",
        source_url: "https://drakestapleton.com/evidence", verification_date: "2026-09-08", status: "DOCUMENTED",
        repro_cmd: None, artifact_hash: None,
    },
    ClaimRecord {
        id: "claim-defiantmob-production", short_claim: "DefiantMob Production Operator Desk with 94 Merged PRs",
        full_wording: "DefiantMob production operator software reached live operation with 250 commits, 94 merged pull requests, and automated member management, ledgers, and payout tracking.",
        category: "Operational History", date_or_period: "Feb 2026 - May 2026", evidence_class: "HISTORICAL RECORD", public_status: "PUBLIC",
        source_url: "https://drakestapleton.com/path", verification_date: "2026-09-08", status: "DOCUMENTED",
        repro_cmd: None, artifact_hash: None,
    },
];

pub struct PracticePoint {
    pub week: &'static str,
    pub lines_added: u32,
    pub commits: u32,
    pub conversation_tokens: u32,
}

pub const PRACTICE_TIMELINE: &[PracticePoint] = &[
    PracticePoint { week: "2025-04-14", lines_added: 6572, commits: 3, conversation_tokens: 0 },
    PracticePoint { week: "2025-04-21", lines_added: 19387, commits: 119, conversation_tokens: 0 },
    PracticePoint { week: "2025-04-28", lines_added: 123323, commits: 549, conversation_tokens: 0 },
    PracticePoint { week: "2025-05-05", lines_added: 1081, commits: 2, conversation_tokens: 0 },
    PracticePoint { week: "2025-05-12", lines_added: 88721, commits: 2, conversation_tokens: 0 },
    PracticePoint { week: "2025-05-19", lines_added: 0, commits: 0, conversation_tokens: 0 },
    PracticePoint { week: "2025-05-26", lines_added: 13845, commits: 11, conversation_tokens: 0 },
    PracticePoint { week: "2025-06-02", lines_added: 24267, commits: 12, conversation_tokens: 0 },
    PracticePoint { week: "2025-06-09", lines_added: 43286, commits: 14, conversation_tokens: 0 },
    PracticePoint { week: "2025-06-16", lines_added: 11589, commits: 2, conversation_tokens: 0 },
    PracticePoint { week: "2025-06-23", lines_added: 0, commits: 0, conversation_tokens: 0 },
    PracticePoint { week: "2025-06-30", lines_added: 0, commits: 0, conversation_tokens: 0 },
    PracticePoint { week: "2025-07-07", lines_added: 0, commits: 0, conversation_tokens: 0 },
    PracticePoint { week: "2025-07-14", lines_added: 0, commits: 0, conversation_tokens: 0 },
    PracticePoint { week: "2025-07-21", lines_added: 0, commits: 0, conversation_tokens: 0 },
    PracticePoint { week: "2025-07-28", lines_added: 0, commits: 0, conversation_tokens: 0 },
    PracticePoint { week: "2025-08-04", lines_added: 0, commits: 0, conversation_tokens: 0 },
    PracticePoint { week: "2025-08-11", lines_added: 4021, commits: 34, conversation_tokens: 0 },
    PracticePoint { week: "2025-08-18", lines_added: 8446, commits: 1, conversation_tokens: 0 },
    PracticePoint { week: "2025-08-25", lines_added: 19879, commits: 35, conversation_tokens: 0 },
    PracticePoint { week: "2025-09-01", lines_added: 14871, commits: 62, conversation_tokens: 0 },
    PracticePoint { week: "2025-09-08", lines_added: 3570, commits: 57, conversation_tokens: 0 },
    PracticePoint { week: "2025-09-15", lines_added: 16196, commits: 59, conversation_tokens: 0 },
    PracticePoint { week: "2025-09-22", lines_added: 16972, commits: 73, conversation_tokens: 0 },
    PracticePoint { week: "2025-09-29", lines_added: 20554, commits: 63, conversation_tokens: 0 },
    PracticePoint { week: "2025-10-06", lines_added: 11240, commits: 42, conversation_tokens: 0 },
    PracticePoint { week: "2025-10-13", lines_added: 12289, commits: 27, conversation_tokens: 0 },
    PracticePoint { week: "2025-10-20", lines_added: 10909, commits: 24, conversation_tokens: 0 },
    PracticePoint { week: "2025-10-27", lines_added: 20061, commits: 31, conversation_tokens: 0 },
    PracticePoint { week: "2025-11-03", lines_added: 10597, commits: 18, conversation_tokens: 0 },
    PracticePoint { week: "2025-11-10", lines_added: 6407, commits: 20, conversation_tokens: 0 },
    PracticePoint { week: "2025-11-17", lines_added: 4322, commits: 12, conversation_tokens: 0 },
    PracticePoint { week: "2025-11-24", lines_added: 25748, commits: 10, conversation_tokens: 0 },
    PracticePoint { week: "2025-12-01", lines_added: 1110, commits: 2, conversation_tokens: 0 },
    PracticePoint { week: "2025-12-08", lines_added: 0, commits: 0, conversation_tokens: 0 },
    PracticePoint { week: "2025-12-15", lines_added: 1308, commits: 1, conversation_tokens: 0 },
    PracticePoint { week: "2025-12-22", lines_added: 0, commits: 0, conversation_tokens: 0 },
    PracticePoint { week: "2025-12-29", lines_added: 15550, commits: 26, conversation_tokens: 0 },
    PracticePoint { week: "2026-01-05", lines_added: 21, commits: 1, conversation_tokens: 0 },
    PracticePoint { week: "2026-01-12", lines_added: 90, commits: 4, conversation_tokens: 0 },
    PracticePoint { week: "2026-01-19", lines_added: 0, commits: 0, conversation_tokens: 0 },
    PracticePoint { week: "2026-01-26", lines_added: 0, commits: 0, conversation_tokens: 0 },
    PracticePoint { week: "2026-02-02", lines_added: 0, commits: 0, conversation_tokens: 0 },
    PracticePoint { week: "2026-02-09", lines_added: 0, commits: 0, conversation_tokens: 0 },
    PracticePoint { week: "2026-02-16", lines_added: 0, commits: 0, conversation_tokens: 0 },
    PracticePoint { week: "2026-02-23", lines_added: 0, commits: 0, conversation_tokens: 0 },
    PracticePoint { week: "2026-03-02", lines_added: 0, commits: 0, conversation_tokens: 0 },
    PracticePoint { week: "2026-03-09", lines_added: 0, commits: 0, conversation_tokens: 0 },
    PracticePoint { week: "2026-03-16", lines_added: 0, commits: 0, conversation_tokens: 0 },
    PracticePoint { week: "2026-03-23", lines_added: 2161, commits: 1, conversation_tokens: 0 },
    PracticePoint { week: "2026-03-30", lines_added: 130, commits: 1, conversation_tokens: 0 },
    PracticePoint { week: "2026-04-06", lines_added: 0, commits: 0, conversation_tokens: 0 },
    PracticePoint { week: "2026-04-13", lines_added: 0, commits: 0, conversation_tokens: 0 },
    PracticePoint { week: "2026-04-20", lines_added: 0, commits: 0, conversation_tokens: 0 },
    PracticePoint { week: "2026-04-27", lines_added: 35445, commits: 3, conversation_tokens: 0 },
    PracticePoint { week: "2026-05-04", lines_added: 0, commits: 0, conversation_tokens: 0 },
    PracticePoint { week: "2026-05-11", lines_added: 0, commits: 0, conversation_tokens: 0 },
    PracticePoint { week: "2026-05-18", lines_added: 0, commits: 0, conversation_tokens: 0 },
    PracticePoint { week: "2026-05-25", lines_added: 0, commits: 0, conversation_tokens: 0 },
    PracticePoint { week: "2026-06-01", lines_added: 0, commits: 0, conversation_tokens: 0 },
    PracticePoint { week: "2026-06-08", lines_added: 7690, commits: 18, conversation_tokens: 0 },
    PracticePoint { week: "2026-06-15", lines_added: 40952, commits: 151, conversation_tokens: 0 },
    PracticePoint { week: "2026-06-22", lines_added: 202356, commits: 497, conversation_tokens: 1102381 },
    PracticePoint { week: "2026-06-29", lines_added: 325049, commits: 604, conversation_tokens: 4339938 },
    PracticePoint { week: "2026-07-06", lines_added: 179568, commits: 388, conversation_tokens: 1501306 },
    PracticePoint { week: "2026-07-13", lines_added: 348023, commits: 444, conversation_tokens: 1002409 },
    PracticePoint { week: "2026-07-20", lines_added: 543713, commits: 439, conversation_tokens: 982287 },
    PracticePoint { week: "2026-07-27", lines_added: 321233, commits: 514, conversation_tokens: 4169111 },
    PracticePoint { week: "2026-08-03", lines_added: 163439, commits: 159, conversation_tokens: 7698265 },
    PracticePoint { week: "2026-08-10", lines_added: 151468, commits: 166, conversation_tokens: 1331888 },
];

pub struct AiWorkspace {
    pub name: &'static str,
    pub measure: &'static str,
    pub body: &'static str,
}

pub const AI_WORKSPACES: &[AiWorkspace] = &[
    AiWorkspace { name: "ChatGPT", measure: "Earliest dated record: 5 Feb 2023", body: "I used ChatGPT to explore consciousness, cosmology, simulation, identity, writing, continuous improvement, and my earliest software ideas." },
    AiWorkspace { name: "Windsurf / Cascade", measure: "40 receipts / 32 pairing records", body: "I wrote rules, described product behavior, paired with Cascade through implementation, and reviewed the project trees it helped me build from April 2025 through May 2026." },
    AiWorkspace { name: "Codex", measure: "1,380 retained threads", body: "I use Codex to execute repository work, coordinate parallel tasks, review changes, verify behavior, and carry delivery across desktop, CLI, Boston, and Raspberry Pi systems." },
    AiWorkspace { name: "Claude Code", measure: "760 retained sessions", body: "I used Claude Code for architecture, deep repository work, implementation, and long coding loops where a system needed sustained attention." },
    AiWorkspace { name: "Grok Build", measure: "1,461 retained sessions", body: "I use Grok Build for hands-on model operations, infrastructure recovery, testing, and rapid build loops across the Mac, Boston host, and Raspberry Pi." },
    AiWorkspace { name: "OpenRouter in MobHub", measure: "4,895 product calls", body: "I orchestrated MobDev, Panel Arena, and member-facing AI features across several model providers, producing 47.8 million input and output tokens during July 2026." },
];

pub struct TokenLayer {
    pub value: &'static str,
    pub label: &'static str,
    pub body: &'static str,
}

pub const TOKEN_LAYERS: &[TokenLayer] = &[
    TokenLayer { value: "32.1M", label: "retained conversation text", body: "I wrote prompts, supplied briefs and context, reviewed answers, and preserved useful human and assistant text across Claude, Codex, Grok, ChatGPT, and Cursor." },
    TokenLayer { value: "47.8M", label: "MobHub product I/O", body: "I orchestrated 4,895 MobDev, Panel Arena, and member-facing AI calls during July 2026, from idea intake through debate and returned product output." },
    TokenLayer { value: "76.6B", label: "coding-agent processing", body: "I ran coding sessions that repeatedly loaded source, tools, cache, and parallel work. This total describes the computational volume behind the work I directed." },
];

pub struct OmegaChapter {
    pub number: &'static str,
    pub part: &'static str,
    pub part_label: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
}

pub const OMEGA_CHAPTERS: &[OmegaChapter] = &[
    OmegaChapter { number: "1", part: "Part I", part_label: "Part I · Core Theory", title: "Algebraic Construction of the Omega-Number Algebra", summary: "Builds a number system where dividing by zero gives a finite value: a fixed universal size Omega tied to the Planck length, times an observer-dependent phase factor, extending complex numbers into a graded algebra." },
    OmegaChapter { number: "2", part: "Part I", part_label: "Part I · Core Theory", title: "Observer-Dependent Limits and Physical Mechanism", summary: "Explains the observer-dependent phase via holonomy of an observer connection traced along the observer's path, deriving transformation rules so different observers recover the same physics." },
    OmegaChapter { number: "3", part: "Part I", part_label: "Part I · Core Theory", title: "Variational Principle and Field Equations", summary: "Derives field equations from a generalized action principle behind Einstein's equations, matching general relativity in ordinary regimes while predicting finite curvature at would-be singularities." },
    OmegaChapter { number: "4", part: "Part I", part_label: "Part I · Core Theory", title: "Conservation Laws and Algebraic Consistency", summary: "Verifies the equations respect spacetime symmetries and energy-momentum conservation via Noether's theorem without algebraic contradiction." },
    OmegaChapter { number: "5", part: "Part I", part_label: "Part I · Core Theory", title: "Physical Predictions and Invariant Quantities", summary: "Derives the headline testable claim: curvature at a black hole's center is a finite number set by the black hole's mass, identical for every observer." },
    OmegaChapter { number: "6", part: "Part II", part_label: "Part II · Observational Predictions", title: "Gravitational Wave Signature Predictions", summary: "Predicts how a finite Omega-scale core at a black hole's center would alter gravitational waves from mergers: post-merger echoes, ringdown tones, inspiral phase shifts, and radiation reaction." },
    OmegaChapter { number: "7", part: "Part II", part_label: "Part II · Observational Predictions", title: "Observer-Dependent Physical Manifestations", summary: "Catalogs observable consequences of the observer-dependent machinery: gravitational geometric-phase effects, measurement-entanglement signatures, relativistic transforms, and cosmic variability." },
    OmegaChapter { number: "8", part: "Part II", part_label: "Part II · Observational Predictions", title: "Quantum Gravity Interface and Divergence Regularization", summary: "Connects the framework to quantum field theory: effective field theory corrections, modified renormalization-group flow, vacuum-fluctuation effects, and black-hole evaporation." },
    OmegaChapter { number: "9", part: "Part II", part_label: "Part II · Observational Predictions", title: "Specific Numerical Predictions for Current Detectors", summary: "Concrete figures for LIGO-Virgo-KAGRA, LISA, Event Horizon Telescope, pulsar timing arrays, and cosmological redshift, including ~10^-4-level deviations from general relativity for LISA." },
    OmegaChapter { number: "10", part: "Part II", part_label: "Part II · Observational Predictions", title: "Error Analysis and Confidence Intervals", summary: "Quantifies the uncertainty budget behind each prediction, spanning numerical-relativity simulation errors, detector calibration, and astrophysical noise." },
    OmegaChapter { number: "11", part: "Part II", part_label: "Part II · Observational Predictions", title: "Comparison with Existing Observational Data", summary: "Scores current measurements (GW150914 ringdown, M87* shadow, pulsar timing) against classical general relativity within errors, showing predicted deviations sit below today's thresholds." },
    OmegaChapter { number: "12", part: "Part II", part_label: "Part II · Observational Predictions", title: "Experimental Validation Pathways", summary: "Maps out a validation timeline across LIGO A+ (2025 to 2030), LISA (2030 to 2040), and next-generation detectors (2040+) with explicit pass/fail criteria." },
];

pub struct SymphonyActor {
    pub id: &'static str,
    pub kind: &'static str,
    pub name: &'static str,
    pub role: &'static str,
    pub started: &'static str,
    pub note: &'static str,
}

pub const SYMPHONY_FIRST_ACTORS: &[SymphonyActor] = &[
    SymphonyActor { id: "drake", kind: "human", name: "Drake Stapleton", role: "Inventor and first operator", started: "2026-07-30", note: "Named Atlas, wrote the first invocation, and retained final approval authority." },
    SymphonyActor { id: "instance", kind: "desk", name: "Sovereign Forge live-ops", role: "First named Symphony instance", started: "2026-07-30", note: "The first documented use of the gated multi-lane process, within Atlas Harness and Sovereign Forge." },
    SymphonyActor { id: "codex", kind: "runtime", name: "Codex · ChatGPT desktop", role: "First Atlas runtime", started: "2026-07-30", note: "Thread 019fb4ec opened at 16:27Z. Atlas began by dividing the task according to risk and cost." },
    SymphonyActor { id: "claude", kind: "reviewer", name: "Claude", role: "First independent catalog", started: "2026-07-30", note: "Produced a behavior catalog and harness requirements from the live run as an independent reviewer." },
    SymphonyActor { id: "grok", kind: "reviewer", name: "Grok", role: "First live observer", started: "2026-07-30", note: "Produced a 16:40Z observation record covering technique, identity, and the thread map." },
];

pub struct SymphonyLane {
    pub name: &'static str,
    pub job: &'static str,
}

pub const SYMPHONY_FIRST_LANES: &[SymphonyLane] = &[
    SymphonyLane { name: "Gatekeeper", job: "Independent review of security and lane boundaries." },
    SymphonyLane { name: "Recovery", job: "Storage recovery and compromised-credential work." },
    SymphonyLane { name: "Publisher", job: "Documented deployment within the approved boundary." },
    SymphonyLane { name: "Backup / DR", job: "Isolated backup audit and non-destructive recovery testing." },
    SymphonyLane { name: "Capability / artifacts", job: "Tool selection and artifact packaging." },
];

pub struct WorkflowPhase {
    pub id: &'static str,
    pub step: &'static str,
    pub title: &'static str,
    pub scope: &'static str,
    pub detail: &'static str,
}

pub const SYMPHONY_PHASES: &[WorkflowPhase] = &[
    WorkflowPhase { id: "admit", step: "01", title: "Admit", scope: "Bind scope, cost, and authority", detail: "The operator admits the mission into a bounded queue with explicit write boundaries, budget limits, and human approval criteria." },
    WorkflowPhase { id: "conduct", step: "02", title: "Conduct", scope: "Reuse prior work and coordinate sequence", detail: "L1 Conductor maps the work order, reuses verified prior artifacts, and stages dependent tasks before dispatching isolated lanes." },
    WorkflowPhase { id: "separate", step: "03", title: "Separate", scope: "Independent L2 stewards and review", detail: "L2 separates Architecture, Independent Review, Evidence, and Operations so no single agent writes and approves the same change." },
    WorkflowPhase { id: "execute", step: "04", title: "Execute", scope: "Focused L3 cells: edits, tests, receipts", detail: "L3 cells execute narrow edits, unit tests, provider probes, and teardown checks inside disjoint worktrees." },
    WorkflowPhase { id: "verify", step: "05", title: "Verify", scope: "Exact candidate proof and teardown", detail: "Independent review challenges assumptions while Evidence collects hashes, test logs, and live readback." },
    WorkflowPhase { id: "close", step: "06", title: "Close", scope: "L2 verdicts, L1 synthesis, human GO", detail: "L2 stewards issue verdicts, L1 synthesizes the mission record, and the human operator grants final GO." },
];

pub struct BirdseyeTrack {
    pub id: &'static str,
    pub title: &'static str,
    pub span: &'static str,
    pub milestones: &'static str,
    pub summary: &'static str,
}

pub const SYMPHONY_TRACKS: &[BirdseyeTrack] = &[
    BirdseyeTrack { id: "1", title: "1 · Harness", span: "18 Jun to 10 Aug 2026", milestones: "4k standing prompt -> codeharness (25 Jul) -> Atlas (27 Jul) -> Boston atlas CLI (10 Aug)", summary: "Evolved from 169 repetitions of a standing prompt into typed primitives ('model proposes, harness disposes'), desktop/remote board :4319, and the Boston CLI." },
    BirdseyeTrack { id: "2", title: "2 · Counterpart", span: "21 Jul to 4 Aug 2026", milestones: "HiveMind (21 Jul) -> Documents/Atlas (28 Jul) -> Four homes -> Intent sealed (4 Aug)", summary: "Established the counterpart architecture across four physical homes (Mac, Pi, Boston, Queen) with sealed intent across two drives." },
    BirdseyeTrack { id: "3", title: "3 · Hive", span: "late Jul to 13 Aug 2026", milestones: "Symphony 3.0 to 4.0 -> Boston hive boots (9-10 Aug) -> Darwin organs -> Pop 815", summary: "Formalized multi-tier orchestration, booted the Boston hive (A->H/B/F), and tested Darwin selection loops capped at 40 active." },
    BirdseyeTrack { id: "4", title: "4 · Isolated law", span: "12 Aug to 13 Aug 2026", milestones: "Isolated law + Gate B (12 Aug) -> L2 factory staged (13 Aug)", summary: "Enforced strict lane separation and Gate B verification before staging the L2 factory pipeline." },
    BirdseyeTrack { id: "5", title: "5 · Image / video", span: "Aug 2026", milestones: "Image GPU (stoppable 4090) -> Video path installed (0 clips)", summary: "Connected on-demand RTX 4090 image generation under explicit stop control and installed the video pipeline without claiming unrendered clips." },
    BirdseyeTrack { id: "6", title: "6 · Where bits live", span: "25 Jul to Aug 2026", milestones: "GitHub history (25 Jul-1 Aug) -> Forgejo save plane (PR #11) -> Boston factory (7 commits)", summary: "Moved primary source persistence onto the Forgejo save plane (Mac origin) and bootstrapped the seven-commit Boston factory." },
];

pub struct TurnStep {
    pub step: &'static str,
    pub role: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
}

pub const ATLAS_TURN_STEPS: &[TurnStep] = &[
    TurnStep { step: "1", role: "Route", title: "Intake and isolation", summary: "A message arrives via local UI or Discord. The server resolves person, conversation, session, and persistence rules before any model answers, keeping every identity in its own authority store." },
    TurnStep { step: "2", role: "Retrieve", title: "Context assembly", summary: "The route gathers only permitted context: recent conversation, durable memories, continuity residuals, scene state, social bonds, mood, habits, conflicts, and enabled hemisphere context." },
    TurnStep { step: "3", role: "Subconscious", title: "Sealed felt state", summary: "A private state engine advances hunger, thirst, fatigue, sleepiness, discomfort, affect, mood, and development from wall-clock time and lived events, blocking direct model writes at its boundary." },
    TurnStep { step: "4", role: "Monologue", title: "Private thought", summary: "A dedicated monologue model runs first and must complete before speech begins. On failure, the turn fails closed with an explicit stage marker instead of silently skipping thought." },
    TurnStep { step: "5", role: "Brain & Spirit", title: "Continuity write and outer answer", summary: "Brain filters the thought into a ledger residual with repetition and loop guards, then Spirit streams the outer answer from the message, same-turn monologue, and permitted context." },
    TurnStep { step: "6", role: "Persist", title: "After-turn record", summary: "Transcript and stage-by-stage pipeline evidence are recorded, updating affect, development, mood, and social continuity while keeping ephemeral probes out of durable operator stores." },
];
