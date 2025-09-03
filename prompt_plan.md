## A) Blueprint (Concise)

**Goal:** A fast, safe Rust CLI that scans VCF files, detects corruption/quality issues, and outputs reports/formats with optional repair/export.

**Key choices**

* Rust 1.75+, Edition 2021, `#![forbid(unsafe_code)]`
* Modules match your spec (cli, config, parser, model, index, detector, report, repair, utils)
* Deterministic outputs; stable hashing via custom `ContactId`; AHash for speed; Rayon for parallelism
* Robust parsing: streaming + unfolding + encoding detection; recoverable errors, strict/lenient modes
* Rules are small, composable units behind a `DetectionRule` trait; run concurrently
* Outputs: text, json, csv first; jsonl streaming; sarif/html later (feature‑gated)
* Tests first at every layer; fixtures for valid/corrupted/edge; snapshot tests for report text

**Deliverables**

* `ccdr` binary + `libccdr` library
* Configurable rules and output
* Benchmarks + CI + release pipeline

---

## B) Iterative Chunks (Epics → Stories)

### Epic 1 — Scaffolding & Quality Gate

1. Crate init, CI, linting, formatting, pre-commit hooks
2. Error type + result alias
3. Logging/tracing setup

### Epic 2 — Config + CLI Skeleton

4. Config structs, TOML loader, defaults, validation
5. CLI args & subcommands (scan/repair/validate/completions), no-op handlers returning codes

### Epic 3 — Core Domain Model & Utilities

6. Core data model (Contact, properties, ids)
7. String utils & email normalization
8. Similarity utilities (stubs) + progress util

### Epic 4 — Parser (Minimal → Streaming)

9. Minimal, single-card parse (FN/N/EMAIL) with unfolding
10. Property parsing + params + value decoding (QP/URI basic)
11. Multi-card + per-file metadata + encoding detection stubs
12. Strict vs lenient handling + warnings

### Epic 5 — Scanning & Indexing

13. Filesystem scanner (recursive, glob, one-per-file toggle)
14. Index builder (by\_email, by\_name, by\_id)

### Epic 6 — Detection Engine & Initial Rules

15. Detection engine + trait
16. Email cross‑contamination rule
17. Name/email mismatch with config patterns
18. Duplicate contacts (exact, structural keys)

### Epic 7 — Reporting

19. Text report (summary + detailed)
20. JSON/CSV reports + JSONL streaming
21. Stats (counts, timings)

### Epic 8 — Wiring: CLI Scan Path

22. End‑to‑end `scan` wiring (parser → index → rules → report)
23. Integration tests & fixtures

### Epic 9 — Performance

24. Rayon parallel scanning
25. Mmap/streaming threshold
26. Benches

### Epic 10 — Repair/Export (MVP)

27. Repair plan analyzer skeleton
28. Exporter (vCard 4.0 minimal)
29. Wire `repair` subcommand with read/write + backups

### Epic 11 — “Nice to Have”

30. SARIF + HTML (feature‑gated)

---

## C) Right-Sized Micro‑Steps (Actionable)

Below, each micro‑step is ≤60 minutes, has **Acceptance Criteria** (AC), and builds on previous. (Numbers map to the epics above.)

### 1. Scaffolding

1.1 Create crate + minimal test; add `#![forbid(unsafe_code)]`.

* **AC:** `cargo test` passes; repo has MIT/Apache-2.0 license; README stub.

1.2 Add dependencies & dev-deps (clap, serde, thiserror, tracing, insta, proptest, tempfile, pretty\_assertions, criterion).

* **AC:** `cargo check` passes in all profiles.

1.3 CI workflow (`.github/workflows/ci.yml`) — build, fmt, clippy, test (stable).

* **AC:** CI green on PR; clippy no warnings (deny warnings).

### 2. Errors & Tracing

2.1 Implement `error.rs` with `CcdrError` and `Result<T>`.

* **AC:** Unit tests cover variants + Display messages.

2.2 Initialize tracing subscriber (env filter + optional color); hook in `main`.

* **AC:** Unit test ensures log level config respected (via capturing logs).

### 3. Config + CLI

3.1 `config.rs` — structs per spec, defaults, `load()` + `load_with_defaults()`, validation (regex compile).

* **AC:** TOML round‑trip test; invalid fuzzy\_threshold rejected.

3.2 `cli.rs` — clap derive with subcommands and global flags; `main.rs` routes but no work.

* **AC:** `--help` golden snapshot with `insta`.

### 4. Model & Utils

4.1 `model` — Contact, Identity, Communications, Property, etc., `ContactId`.

* **AC:** Serde (when needed) derives compile; constructor tests; id stable across same input.

4.2 `utils/string.rs` — email normalization (lowercase, trim, punycode); remove zero-width.

* **AC:** Tests for whitespace, IDNA, case.

4.3 `utils/progress.rs` — thin wrapper around `indicatif` (feature off by default in tests).

* **AC:** Compiles; no runtime tests needed.

### 5. Parser (MVP)

5.1 `parser/vcard.rs` — unfold lines (RFC 6350 rule).

* **AC:** Tests: folded lines join; tabs/spaces supported.

5.2 Parse single card: BEGIN/END capture, properties FN/N/EMAIL minimal; map into `Contact`.

* **AC:** Provided sample vCard yields 1 contact with FN/N/EMAIL populated.

5.3 `parser/properties.rs` — parse name/params/value split; params map; basic QP decode helper (ASCII only).

* **AC:** Property parse table tests.

5.4 Multi‑card per file; SourceInfo track (file, card index).

* **AC:** Fixture with 2 cards → 2 contacts with correct indices.

5.5 Encoding detection stub: detect UTF‑8 BOM/UTF‑16 BOM; fallback UTF‑8.

* **AC:** Tests for BOM inputs.

5.6 Strict vs lenient: emit `ParseWarning`; configurable policy (warn/skip/error).

* **AC:** Tests assert behavior per policy.

### 6. Scanner & Index

6.1 `scanner.rs` — walkdir; glob include; `--recursive` & `--one-per-file`.

* **AC:** Tempdir fixture; discovers intended files only.

6.2 `index/builder.rs` + `index/...` — by\_email, by\_name, by\_id; basic arena vec.

* **AC:** Indexing tests; lookups return expected refs; stats updated.

### 7. Detection

7.1 `detector/engine.rs` + trait; run rules sequentially; sort issues by severity/type.

* **AC:** Empty rule set returns empty report.

7.2 Rule: Email cross‑contamination.

* **AC:** 2 contacts w/ same normalized email but different names produce 1 High issue.

7.3 Rule: Name/email mismatch (regex from config).

* **AC:** Matches pattern produces High issue with pattern id + confidence.

7.4 Rule: Duplicate contacts (exact structural key: normalized name + set(emails)).

* **AC:** Two identical contacts → 1 Medium Duplicate issue.

### 8. Reporting

8.1 Text report generator (summary, issues grouped, recommendations optional).

* **AC:** Snapshot stable; counts correct; icons optional.

8.2 JSON + CSV + JSONL streaming writer.

* **AC:** Schema tests; CSV headers stable; JSONL 1 object per issue.

8.3 Basic statistics: total contacts, files, elapsed time.

* **AC:** Included in text/json outputs.

### 9. Wire Scan

9.1 Wire `scan` command: load config → discover files → parse → index → run rules → report (stdout/file).

* **AC:** End‑to‑end integration test on small fixtures; exit code 0; file output matches snapshot.

9.2 `--fail-on-high` returns non‑zero when any High/Critical.

* **AC:** Integration test asserts exit code.

9.3 `--json-lines` streams issues as produced.

* **AC:** Pipe-like test on fixture.

### 10. Performance

10.1 Add Rayon; parallelize file parsing (configurable threads).

* **AC:** Results deterministic, order-insensitive; test sorts before compare.

10.2 Memory map threshold (feature `mmap`); fallback path unaffected.

* **AC:** Compiles under both `--features mmap` and default.

10.3 Criterion benches scaffold for parser/index.

* **AC:** `cargo bench` compiles; simple run works locally.

### 11. Repair & Export (MVP)

11.1 `repair` types: actions/plan/analyzer (no complex merging).

* **AC:** Given issues, produces a plan with target files and actions.

11.2 Exporter: vCard 4.0 minimal (UID, FN, N, EMAIL).

* **AC:** Round‑trip test: parse → export → parse; values preserved.

11.3 Wire `repair` CLI: read JSON report, create backups, write outputs to dir.

* **AC:** Integration test on tempdir paths; backups created when enabled.

### 12. Optional Outputs

12.1 SARIF generator (basic) + HTML (tera) behind features `sarif`/`html-reports`.

* **AC:** Feature-gated compiles; simple snapshot.

---

## D) Micro‑Step Review

* Each micro‑step compiles in isolation and has tests.
* No big leaps (e.g., parser starts minimal and grows).
* Early system wire-up (9.1) ensures no orphaned modules.
* Parallelism, mmap, and fancy outputs come late and feature‑gated to avoid early complexity.
* “Repair” shipped as MVP with safe, reversible actions.

Looks right‑sized. Let’s ship the prompts.

---

## E) TDD Prompts for a Code‑Gen LLM

> Notes:
>
> * Each prompt is **self-contained** and assumes the previous prompt’s work exists and compiles.
> * Use **tests-first** inside the repo.
> * Keep code idiomatic, documented, and `#![forbid(unsafe_code)]`.
> * Prefer small, pure helpers; avoid global state.
> * Maintain deterministic ordering in outputs for tests.

---

### Prompt 1 — Scaffold crate, licenses, CI, and quality gates ✅ COMPLETED

```text
You are implementing a Rust CLI crate named `ccdr`.

Goal: Create a new Rust binary+library crate with strict quality gates and CI.

Do:
1) Initialize Cargo crate with `src/main.rs` and `src/lib.rs`. Add at top of both: `#![forbid(unsafe_code)]`.
2) Add MIT AND Apache-2.0 dual licenses; include LICENSE-MIT and LICENSE-APACHE.
3) Populate `Cargo.toml` minimally: package name `ccdr`, edition `2021`, rust-version `1.75`.
4) Add `.github/workflows/ci.yml` that runs on push+PR:
   - cache cargo
   - `cargo fmt --all -- --check`
   - `cargo clippy --all-targets -- -D warnings`
   - `cargo test --all --all-features`
5) Add `rustfmt.toml` (edition 2021) and a minimal `README.md`.
6) Create a trivial unit test in `tests/sanity.rs` that asserts `2+2=4`.

Acceptance:
- `cargo fmt`, `cargo clippy`, `cargo test` pass locally.
- CI config exists and is valid YAML.
```

---

### Prompt 2 — Dependencies & project profiles ✅ COMPLETED

```text
Augment `Cargo.toml`:

[dependencies]
anyhow = "1.0"
thiserror = "1.0"
clap = { version = "4.4", features = ["derive", "env"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
toml = "0.8"
csv = "1.3"
regex = "1.10"
unicode-normalization = "0.1"
idna = "0.5"
indexmap = { version = "2.1", features = ["serde"] }
ahash = "0.8"
smallvec = "1.11"
rayon = "1.8"
crossbeam-channel = "0.5"
parking_lot = "0.12"
walkdir = "2.4"
colored = "2.1"
indicatif = "0.17"
tera = { version = "1.19", optional = true }
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }
chrono = { version = "0.4", features = ["serde"] }
tokio = { version = "1", features = ["rt-multi-thread", "macros"] }
async-trait = "0.1"
futures = "0.3"
memmap2 = { version = "0.9", optional = true }

[dev-dependencies]
criterion = { version = "0.5", features = ["html_reports"] }
tempfile = "3.8"
pretty_assertions = "1.4"
proptest = "1.4"
insta = { version = "1.34", features = ["json"] }
assert_cmd = "2.0"
predicates = "3.1"

[features]
default = ["mmap"]
mmap = ["memmap2"]
html-reports = ["tera"]
sarif = []

[profile.release]
lto = true
codegen-units = 1
strip = true
opt-level = 3

Ensure `cargo check` passes.
```

---

### Prompt 3 — Error type and result alias ✅ COMPLETED

```text
Create `src/error.rs` with:

- `CcdrError` enum using `thiserror::Error`, variants:
  Io(std::io::Error), Config(String), Parse{ file: PathBuf, message: String, source: Option<Box<dyn Error+Send+Sync>> }, Detection(String), Encoding{ file: PathBuf, message: String }, Repair(String), Validation(String)
- `pub type Result<T> = std::result::Result<T, CcdrError>;`

Add unit tests in `src/error.rs` (cfg(test)) to validate `Display` messages and conversions (`From<std::io::Error>`).

Wire into `src/lib.rs`: `pub mod error; pub use error::{CcdrError, Result};`.

Acceptance: `cargo test` passes.
```

---

### Prompt 4 — Tracing setup ✅ COMPLETED

```text
Add `src/main.rs`:

- Initialize `tracing_subscriber` with env filter (default INFO) and optional ANSI based on a `--no-color` flag later (placeholder now).
- Emit a debug log "ccdr starting up" on program start.

Add a test in `tests/logging.rs` that runs a small function initializing the subscriber with a temp writer (use `tracing_subscriber::fmt().with_test_writer()`), ensuring no panic and that a log can be emitted.

Acceptance: `cargo test` passes.
```

---

### Prompt 5 — Config types, defaults, loader, validation ✅ COMPLETED

```text
Implement `src/config.rs`:

- Mirror the TOML structure from the specification (general, parser, normalization, detection, output, repair, mismatch_patterns).
- Provide `#[derive(Serialize, Deserialize, Debug, Clone, Default)]` for top-level `Config` and sub-structs.
- `impl Config { pub fn load(path: &Path) -> Result<Self>; pub fn load_with_defaults(path: Option<&Path>) -> Result<Self>; pub fn validate(&self) -> Result<()>; }`
- Validation: compile regexes from `mismatch_patterns`; ensure duplicate threshold in [0,1].

Add unit tests:
- Load from TOML string via temp file; assert defaults applied when fields missing.
- Invalid threshold triggers `Validation` error.

Export from lib: `pub mod config; pub use config::Config;`.

Acceptance: `cargo test` passes.
```

---

### Prompt 6 — CLI skeleton (commands only) ✅ COMPLETED

```text
Create `src/cli.rs`:

- `Cli` with global flags: verbose (count), quiet (bool), no_color (bool).
- Subcommands: Scan{ path: PathBuf, recursive: bool, glob: Vec<String>, output: enum OutputFormat (Text/Json/Csv/Html/Sarif/JsonLines), out_file: Option<PathBuf>, config: Option<PathBuf>, threads: Option<usize>, one_per_file: bool, fail_on_high: bool, json_lines: bool, stats: bool, skip_photos: bool, strict: bool }, Repair{ report: PathBuf, output_dir: PathBuf, backup: bool, auto_fix: bool, interactive: bool }, ValidateConfig{ config: PathBuf }, Completions{ shell: clap_complete::Shell }.

- `pub fn run(cli: Cli) -> Result<i32>` returning exit codes only (no behavior yet). Match subcommands and return 0.

Main (`src/main.rs`):
- Parse `Cli` and call `cli::run`; exit with returned code.

Test:
- Use `assert_cmd` to run `ccdr --help` and snapshot help text with `insta`.
- Verify each subcommand parses (e.g., `ccdr scan . --output json` returns 0 via `assert_cmd`).

Acceptance: `cargo test` passes.
```

---

### Prompt 7 — Core model (Contact, properties, ids) ✅ COMPLETED

```text
Create `src/model/mod.rs`, `contact.rs`, `issue.rs` (structs only for now), `normalization.rs` (empty stub).

- Implement types exactly per spec (Contact, SourceInfo, ContactIdentity, NameFields, Communications, Email, EmailType, PropertyBag/Property/PropertyValue, ContactId(u64), ContactMetadata, VCardVersion).
- Add helper: `impl Contact { pub fn display_name(&self) -> Option<String> { ... } }` preferring FN, falling back to N.

- Provide `ContactId` stable constructor: `pub fn from_strs(parts: &[&str]) -> ContactId` using `ahash::AHasher` seeded with a constant; include unit test that same parts yield same id across runs.

Wire exports in `lib.rs`: `pub mod model;`.

Tests:
- Construct a Contact with FN/N/EMAIL and assert `display_name`.
- Ensure `EmailType::Custom("x")` round-trips via `Debug` (no serde required yet).

Acceptance: `cargo test` passes.
```

---

### Prompt 8 — String utilities (email normalization) ✅ COMPLETED

```text
Create `src/utils/mod.rs` and `src/utils/string.rs`.

Implement:
- `pub fn normalize_email(raw: &str) -> String`: trim, collapse inner whitespace to single (if any), lowercase local+domain, IDNA domain via `idna::domain_to_ascii`, remove zero-width chars, strip surrounding quotes.

Add tests:
- "  John.Doe@EXAMPLE.COM  " -> "john.doe@example.com"
- "büro@exämple.org" -> "büro@xn--exmple-cua.org" (local unchanged, domain punycoded)
- Zero-width joiners removed.

Export `utils` from lib.

Acceptance: `cargo test` passes.
```

---

### Prompt 9 — Parser: line unfolding ✅ COMPLETED

```text
Create `src/parser/mod.rs` and `src/parser/vcard.rs`.

Implement `fn unfold_lines(input: &str) -> Vec<String>`:
- Split by CRLF or LF; lines that start with SP or TAB are continuations of previous; concatenate without the leading whitespace.

Tests:
- Given a folded EMAIL property, unfolding yields a single logical line.
- Handle Windows and Unix line endings.

Acceptance: `cargo test` passes.
```

---

### Prompt 10 — Property parsing (name;params\:value)

```text
Add `src/parser/properties.rs`:

- `pub struct RawProperty { pub name: String, pub params: IndexMap<String, String>, pub value: String }`
- `pub fn parse_property_line(line: &str) -> Result<RawProperty>`:
  - Split at first `:`
  - Left side split by `;` → first is name (uppercased), rest are `KEY=VAL` (VAL may be quoted)
  - Collect params in insertion order

Tests:
- `EMAIL;TYPE=WORK;PREF=1:john@example.com`
- Quoted params with semicolons inside quotes.

Acceptance: `cargo test` passes.
```

---

### Prompt 11 — Minimal VCard → Contact mapping (single card) ✅ COMPLETED

```text
In `parser/vcard.rs`:

- `pub fn parse_vcard_str(s: &str, file: &Path) -> Result<Vec<Contact>>`
- Use `unfold_lines`; detect `BEGIN:VCARD` / `END:VCARD` blocks.
- For each block, parse properties with `parse_property_line`.
- Map FN/N/EMAIL:
  - FN -> ContactIdentity.full_name
  - N: "family;given;additional;prefix;suffix" → `NameFields`
  - EMAIL: push `Email { value, normalized: normalize_email(&value), types: from TYPE params, preference: PREF as u8 }`

- Fill `SourceInfo` (file path, card_index, dummy line range for now), `ContactMetadata` minimal (version best‑effort by VERSION property; Unknown otherwise), `id` via `ContactId::from_strs(&[fn or n, first email])`.

Tests:
- Parse provided 3.0 sample (FN/N/EMAIL) → fields set as expected.

Acceptance: `cargo test` passes.
```

---

### Prompt 12 — Encoding detection (BOM stubs) ✅ COMPLETED

```text
Create `src/parser/encoding.rs`:

- `pub enum Encoding { Utf8, Utf16Le, Utf16Be, Windows1252, Iso8859_1 }`
- `pub struct EncodingDetector { pub confidence_threshold: f32 }`
- `impl EncodingDetector { pub fn detect_prefix(bytes: &[u8]) -> Encoding { ... } }`:
  - If BOM 0xEF,0xBB,0xBF → Utf8; 0xFF,0xFE → Utf16Le; 0xFE,0xFF → Utf16Be; else Utf8.

- For now, parser reads strings (tests feed &str), file IO and transcoding come later.

Tests:
- BOM inputs return correct encoding.

Acceptance: `cargo test` passes.
```

---

### Prompt 13 — Strict vs lenient malformed handling ✅ COMPLETED

```text
Add to `parser/vcard.rs`:

- `#[derive(Clone, Copy, Debug)] pub enum MalformedPolicy { Skip, Warn, Error }`
- `pub struct ParserConfig { pub strict_mode: bool, pub malformed: MalformedPolicy }` with `Default`.
- Modify `parse_vcard_str` to:
  - If a property line cannot parse: Skip+record warning (Warn), Skip silently (Skip), or return Error.
- Add `ParseWarning` into `ContactMetadata.parse_warnings`.

Tests:
- Broken property under each policy behaves accordingly.

Acceptance: `cargo test` passes.
```

---

### Prompt 14 — Multi-card; SourceInfo line ranges ✅ COMPLETED

```text
Enhance `parse_vcard_str`:

- Track 0-based line numbers before unfolding; compute approximate `(start,end)` for a card (use raw indices; okay if approximate).
- Support multiple cards per string; increment `card_index`.

Tests:
- Input with two cards yields distinct `card_index` and non-overlapping line ranges.

Acceptance: `cargo test` passes.
```

---

### Prompt 15 — Filesystem scanner ✅ COMPLETED

```text
Create `src/scanner.rs`:

- `pub struct ScanOptions { pub recursive: bool, pub glob: Vec<String>, pub one_per_file: bool }`
- `pub fn discover_files(root: &Path, opts: &ScanOptions) -> Result<Vec<PathBuf>>`
  - Use `walkdir`, apply recursion and `globset`-like matching: for now, simple `*.vcf` suffix match is fine; treat `glob` entries as case-insensitive suffixes (e.g., ".vcf", ".VCF").

- `pub fn parse_file_to_contacts(path: &Path, parser_cfg: &ParserConfig) -> Result<Vec<Contact>>` — read file as UTF-8 string for now, call `parse_vcard_str`.

Tests:
- Tempdir with files; glob filters.
- `one_per_file` not used yet (placeholder).

Acceptance: `cargo test` passes.
```

---

### Prompt 16 — Index builder (by\_email, by\_name, by\_id)

```text
Create `src/index/mod.rs` and `src/index/builder.rs`:

- `pub struct ContactRef(pub usize);`
- `pub struct ContactIndex { pub by_email: AHashMap<String, Vec<ContactRef>>, pub by_name: AHashMap<String, Vec<ContactRef>>, pub by_id: AHashMap<ContactId, Vec<ContactRef>>, pub contacts: Vec<Contact> }`

- `impl ContactIndex { pub fn new() -> Self; pub fn add(&mut self, c: Contact) -> ContactRef; pub fn all_contacts(&self) -> impl Iterator<Item=&Contact>; }`
- Populate maps on `add` using `display_name().map(|n| n.to_lowercase())` and each email.normalized.

Tests:
- Add multiple contacts; lookups return expected refs.

Acceptance: `cargo test` passes.
```

---

### Prompt 17 — Detection engine trait & runner ✅ COMPLETED

```text
Create `src/detector/mod.rs`, `engine.rs`:

- `#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)] pub enum IssueSeverity { Critical, High, Medium, Low, Info }`
- `#[derive(Debug, Clone)] pub struct DetectedIssue { pub severity: IssueSeverity, pub description: String, pub affected_items: Vec<AffectedItem>, /* id, type, metadata can be stubs for now */ }`
- `#[derive(Debug, Clone)] pub struct AffectedItem { pub file_path: PathBuf, pub card_index: Option<usize>, pub contact_name: Option<String>, pub contact_email: Option<String> }`

- Trait:
```

\#\[async\_trait::async\_trait]
pub trait DetectionRule: Send + Sync {
fn id(\&self) -> \&str;
fn severity(\&self) -> IssueSeverity;
async fn detect(\&self, index: \&ContactIndex) -> crate::Result\<Vec<DetectedIssue>>;
}

```

- `pub struct DetectionEngine { pub rules: Vec<Box<dyn DetectionRule>> }`
- `impl DetectionEngine { pub async fn run(&self, index: &ContactIndex) -> crate::Result<Vec<DetectedIssue>> { /* sequential for now; sort by severity then id */ } }`

Tests:
- Empty rules → empty issues.

Acceptance: `cargo test` passes.
```

---

### Prompt 18 — Rule: Email cross-contamination ✅ COMPLETED

```text
Create `src/detector/rules/mod.rs` and `email_cross.rs`.

- Rule groups contacts by normalized email; if same email used by >1 contact with distinct normalized display names → High issue.
- `AffectedItem` includes file_path/card_index/contact_name/email for each conflicting contact.

Tests:
- Two contacts "Alice" and "Bob" with "shared@example.com" triggers one High issue listing both.

Acceptance: `cargo test` passes.
```

---

### Prompt 19 — Rule: Name/email mismatch (config patterns) ✅ COMPLETED

```text
Create `src/detector/rules/mismatch.rs`.

- Accept a vec of patterns `{ id, name_regex, email_regex, confidence, description }`.
- For each contact+email: if both regexes match, emit High issue with description containing pattern id and confidence.

Tests:
- Provide a pattern for name "mendler" and email "engates"; a contact "Mendler" with such email triggers issue.

Acceptance: `cargo test` passes.
```

---

### Prompt 20 — Rule: Duplicate contacts (exact/structural) ✅ COMPLETED

```text
Create `src/detector/rules/duplicates.rs`.

- Compute a dedup key per contact: lowercase display_name + sorted set of normalized emails. Contacts with the same key and count>1 emit Medium issue listing count and affected items.

Tests:
- Two identical contacts trigger one issue; three → one issue with count=3.

Acceptance: `cargo test` passes.
```

---

### Prompt 21 — Report: text ✅ COMPLETED

```text
Create `src/report/mod.rs` and `text.rs`:

- `pub fn render_text(issues: &[DetectedIssue], stats: &Statistics, show_recommendations: bool) -> String`
- `Statistics { total_contacts, total_files, processing_time: Duration }`
- Group issues by severity; produce readable text (ASCII only for now) deterministic order.

Snapshot tests with `insta`: one with no issues, one with mixed issues.

Acceptance: snapshots stable.
```

---

### Prompt 22 — Report: JSON / CSV / JSONL ✅ COMPLETED

```text
Add `json.rs` and `csv.rs`:

- JSON schema structs `{ version, timestamp, summary, issues }` minimal; `serde` serialize.
- CSV: header ["severity","description","file","card_index","contact_name","email"].

- JSONL: function that writes one JSON per issue to a `Write` sink.

Tests:
- JSON round-trip (de/serialize issues).
- CSV header and rows match expected.

Acceptance: `cargo test` passes.
```

---

### Prompt 23 — Stats collection ✅ COMPLETED

```text
Create `src/report/formatter.rs` or a small `stats.rs`:

- `pub struct RunStats { pub total_files: usize, pub total_contacts: usize, pub started: Instant }` + `finish()` to compute duration.
- Use in scan pipeline (wiring later).

Unit tests: trivial.

Acceptance: compiles.
```

---

### Prompt 24 — Wire `scan` end-to-end (sequential) ✅ COMPLETED

```text
Modify `src/cli.rs` and add `src/bin/scan.rs` (or inside main):

- For `Commands::Scan`:
  - Load config (if provided).
  - Discover files.
  - For each file: parse to contacts (strict or not per flag).
  - Build index.
  - Create detection engine with three rules (cross, mismatch [from config], duplicates).
  - Run detections (await).
  - Render report in requested format to stdout or `--out-file`.
  - Respect `--fail-on-high` for exit code.
  - Respect `--json-lines` streaming path (bypass other formats).

Integration tests (`tests/integration/basic.rs`):
- Create tempdir with a small `.vcf` fixture (2 cards, one issue).
- Run `ccdr scan <dir> --output json` and assert JSON parses and contains expected issue types.
- Test `--fail-on-high` returns non-zero when needed.

Acceptance: `cargo test` passes.
```

---

### Prompt 25 — Progress & stats flags ✅ COMPLETED

```text
Add progress bars (indicatif) when stdout is a TTY and `--quiet` is false. Add `--stats` to print summary line to stderr after completion (e.g., "files: N, contacts: M, time: Xms").

Tests:
- In tests, disable progress (treat as non-TTY); unit test for formatting function only.

Acceptance: `cargo test` passes.
```

---

### Prompt 26 — Parallel scanning (Rayon) with deterministic results

```text
In `scanner.rs`:

- Add optional thread pool size from CLI `--threads`.
- Use `par_iter()` over files, parse contacts per file independently, collect Vec<Vec<Contact>>, then flatten and **sort** contacts by (file_path, card_index) to stabilize order.

Add test:
- Create 20 small fixture files; verify outputs are identical between single-threaded and threaded runs (compare serialized JSON of issues after sorting).

Acceptance: `cargo test` passes.
```

---

### Prompt 27 — Memory map threshold (feature `mmap`)

```text
Add `LargeFileParser` in `parser/vcard.rs` or new `large_file.rs`:

- `use_mmap_threshold: usize` default 1<<20.
- If file size > threshold and feature `mmap` enabled: map and parse string slice; else read to buffer.

Tests:
- Use small files; feature compiles both with and without `--no-default-features`.

Acceptance: `cargo test` passes in both feature sets.
```

---

### Prompt 28 — Benches

```text
Create `benches/parser.rs` and `benches/index.rs`:

- Parser bench generates an in-memory VCF with 10k small contacts and measures `parse_vcard_str`.
- Index bench measures add of 5k contacts.

Acceptance: `cargo bench` compiles (execution optional).
```

---

### Prompt 29 — Repair engine skeleton

```text
Create `src/repair/mod.rs`, `analyzer.rs`, `suggestions.rs`, `exporter.rs` (exporter in next prompt).

- `RepairActionType` enum: RemoveDuplicate, MergeContacts, FixEncoding, RegenerateUid, NormalizeEmail, RemoveProperty, UpdateProperty.
- `RepairAction { action_type, target (file_path, card_index, property), parameters: HashMap<String,String> }`
- `RepairPlan` collects actions; `optimize()` may coalesce duplicates.
- `analyze_issues(issues: &[DetectedIssue]) -> RepairPlan`:
  - For DuplicateContacts → MergeContacts (placeholder)
  - For EncodingInconsistency → FixEncoding
  - For MalformedUid → RegenerateUid
  (Only create actions; execution later.)

Tests:
- Given synthetic issues, plan contains expected actions.

Acceptance: `cargo test` passes.
```

---

### Prompt 30 — Exporter (vCard 4.0 minimal)

```text
In `repair/exporter.rs`:

- `pub struct ContactExporter { /* options: deduplicate(bool), normalize(bool), validate(bool), split_files(bool), max_contacts_per_file */ }`
- `pub fn export_vcard(contact: &Contact) -> String`:
  - BEGIN/END, VERSION:4.0, UID (generate if missing via ContactId), FN, N (structured), EMAIL entries (TYPE=...;PREF)
- Helpers to escape values per vCard rules (escape commas/semicolons/backslashes).
- `export_clean(contacts: &[Contact], dir: &Path)` minimal single file write for now.

Tests:
- Round-trip: construct Contact → export → parse_vcard_str → expect equivalent fields.

Acceptance: `cargo test` passes.
```

---

### Prompt 31 — Wire `repair` CLI

```text
Modify `Commands::Repair` handling:

- Read JSON report (the one produced by `--output json`).
- Convert to `DetectedIssue` list (reuse JSON schema).
- Call `analyze_issues()` to get `RepairPlan`.
- If `backup`: copy original files with suffix `.backup`.
- For MVP: if `auto_fix`: for RemoveDuplicate/MergeContacts, just **export** current unique contacts to `--output-dir` without modifying source; log actions taken.
- Print a summary report to stdout and return 0.

Integration tests:
- Use tempdir with issues.json (fabricated) and a small input set. Assert files are written to output dir and backups created when flag enabled.

Acceptance: `cargo test` passes.
```

---

### Prompt 32 — ValidateConfig command

```text
Implement `ValidateConfig`: read TOML file → `Config::load()` → `validate()`; print "valid" or error to stderr.

Test with two fixtures: valid and invalid.

Acceptance: `cargo test` passes.
```

---

### Prompt 33 — JSONL streaming path

```text
Support `--json-lines` in `scan`:

- Instead of collecting all issues, stream detections: run rules one by one and write issues as JSONL to stdout as they are produced.
- Ensure flushing and that `--out-file` is supported for streaming too.

Test:
- Run on small fixture; count lines equals number of issues; lines are valid JSON.

Acceptance: `cargo test` passes.
```

---

### Prompt 34 — Feature-gated SARIF (basic)

```text
Under `#[cfg(feature="sarif")]` add `report/sarif.rs`:

- Minimal SARIF v2.1.0 writer mapping our issues to `runs[].results[]` with severity levels.

Add a unit test behind the feature that asserts JSON structure keys exist.

Ensure build without feature still compiles.

Acceptance: `cargo test` (default) and `cargo test --features sarif` both pass.
```

---

### Prompt 35 — Feature-gated HTML report (tera)

```text
Under `#[cfg(feature="html-reports")]` add `report/html.rs`:

- Embed a tiny HTML template via `include_str!`.
- Render summary counts and a table of issues.

Test under feature flag with snapshot of generated HTML.

Acceptance: `cargo test --features html-reports` passes.
```

---

### Prompt 36 — Polishing: exit codes, verbosity, coloring

```text
Finalize behaviors:
- `--quiet` suppresses progress + non-error logs.
- `-v/-vv/-vvv` map to INFO/DEBUG/TRACE.
- `--no-color` disables colored output (use `colored` gated behind detection of isatty).

Add tests:
- Unit tests for a helper that maps verbosity count to tracing filter string.
- Ensure text report does not emit color codes when disabled.

Acceptance: `cargo test` passes.
```

---

### Prompt 37 — Docs & examples

```text
Add `examples/`:
- `basic_usage.rs`: parse one file and print text report by calling library APIs.
- `custom_rules.rs`: shows how to add a bespoke rule implementing `DetectionRule`.

Update README with usage examples and CLI help excerpt.

Acceptance: `cargo test` still passes; `cargo run --example basic_usage` compiles.
```

---

### Prompt 38 — Bench harness cleanup & release profile

```text
Add a `criterion` group and `criterion_main!` in benches; ensure README mentions `cargo bench`.

Double-check `profile.release` settings in `Cargo.toml`. Add `profile.bench` inheriting from release.

Acceptance: `cargo bench` compiles.
```

---

### Prompt 39 — Final end‑to‑end integration test (golden)

```text
Create `tests/integration/end_to_end.rs`:

- Build a synthetic corpus:
  - valid/ok.vcf with 2 clean contacts
  - corrupted/bad.vcf with: same email across two names; malformed param line; duplicate contacts
- Run: `ccdr scan <root> --recursive --output json` and parse JSON; assert:
  - At least one High (cross/mismatch), one Medium (duplicate), and one Info (parse warning if lenient)
- Run: `ccdr scan <root> --fail-on-high` returns nonzero.

Acceptance: `cargo test` passes.
```

---

### Prompt 40 — Release checklist

```text
Create `.github/workflows/release.yml` to build binaries for linux/macos/windows on tags, and attach artifacts.

Add `CHANGELOG.md` with 0.1.0 notes.

Ensure `--version` prints crate version.

Acceptance: CI config valid; `ccdr --version` prints version.
```

---

## F) Done: Everything Wires Together

* After Prompt 24, the CLI path is functional (sequential).
* Prompt 26 switches to parallel safely with deterministic stable sorting.
* Repair/export is MVP but integrated (Prompt 31).
* Optional outputs are gated and don’t disturb core flow.

---

## G) Bonus Guardrails & Conventions

* Add `clippy.toml`: `warn = ["clippy::pedantic"]` with a local allowlist for common pedantic lints you intentionally relax.
* Public API doc comments (`///`) on all exported items.
* Use `#[non_exhaustive]` on enums intended to evolve (e.g., `IssueType` once added).
* Keep test fixtures under `tests/fixtures/{valid,corrupted,edge_cases}` and reuse across unit/integration with a helper to load by relative path.
* Snapshot tests pin outputs; bump snapshots intentionally with `INSTA_UPDATE=auto` in a controlled PR.
