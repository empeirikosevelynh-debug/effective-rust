# Crate discovery and evaluation

Use this file when `std`/`core`/`alloc` and the current workspace (including
dependencies already in `Cargo.toml`) do not provide what you need. Adopt a
**liberal, crate-first posture**: welcome well-maintained, modern, high-quality
community crates both to **prevent hand-rolled code up front** and to
**supplant existing hand-rolled code** with the crate's abstracted API while
preserving observable behaviour. Adding a crate is a visible decision, not a
research project: take fast signals first, go deeper only on a shortlist, and
stop at the first crate that is maintained, modern, documented, licensed for
the project, and free of active advisories.

A project's `CLAUDE.md`/`AGENTS.md`, `Cargo.toml`, `deny.toml` and CI
override anything here. An existing workspace dependency wins over a
better-looking new one. The std and well-known-crate tables in
`already-exists.md` are the first lookup; this file is what you run when
those tables miss, or when you must choose among alternatives.

## Sources (in priority order)

| Resource | Role | Notes |
|---|---|---|
| [lib.rs](https://lib.rs/) | Discovery and ranking | Preferred starting point. Ranking favours stable, maintained, popular crates and surfaces similar alternatives. Raw download counts are noisy. |
| [crates.io](https://crates.io/) | Official metadata | Source of truth for published crates. `cargo search "keyword"` or the crates.io API. |
| [docs.rs](https://docs.rs/) | Documentation | Automatic docs for every published crate. Always check the version you intend to pin, not `latest` by habit. |
| [RustSec](https://rustsec.org/) | Security | Advisory database. Flag any active advisories before adopting. `cargo audit` if it is installed. |
| [blessed.rs](https://blessed.rs/crates) | Curated shortlist | High-signal starting point for common categories. Still useful; it sits inside this process, it does not replace it. |

`cargo info <crate>` remains the local metadata check: description, versions,
MSRV, features, licence. `cargo tree -p <crate>` shows transitive size.
Full URLs live in `resources.md`.

## Companion skills (Claude Code)

Install these alongside effective-rust. They are part of the process, not
optional extras. Use them when they are available; when they are not, run
the same steps against the sources above (`cargo search`, `cargo info`,
docs.rs, the crate's repository, RustSec) and still stop at a shortlist.

- **actionbook/rust-skills** (enabled)
  Skills-only: `npx skills add actionbook/rust-skills`
  Full plugin (hooks + auto meta-cognition + background agents):
  `/plugin marketplace add actionbook/rust-skills`
  then `/plugin install rust-skills@rust-skills`

  Provides the three-layer router (`rust-router`), live crate/version/docs
  fetching (`rust-learner`, `/crate-info`, `/docs`), coding guidelines,
  ownership/concurrency/error/performance skills, domain packs, and dynamic
  skills generated from `Cargo.toml` via `/sync-crate-skills`. Complements
  this skill's idiomatic gates with real-time ecosystem data and deeper
  problem tracing. Prefer it for live version and docs signals.

- **rust-crate-discovery** (`full-stack-skills/rust-skills`)
  `npx skills add full-stack-skills/rust-skills --skill rust-crate-discovery -a claude-code`
  Searches crates.io and scores candidates (crates.io + docs.rs + GitHub +
  RustSec) across adoption, maintenance, docs, maturity, community and
  licence. Flags red concerns. Run it on the shortlist, not on every hit.

  **Liberal-adoption interpretation:** `rust-crate-discovery` measures *health*,
  not *fitness* or modernity, and weights adoption/maturity heavily (including
  a `≥1k downloads` shortlist hint). Do not let a lower download count, newer
  release history, `0.x` version, or small contributor count automatically
  push you back to hand-rolling. A modern, niche, or newer crate with clean
  APIs, good docs, active maintenance (or a trusted maintainer's track
  record), an acceptable licence, and no RustSec advisories is welcome. Keep
  hard blocks strictly for active RustSec advisories, missing auditable source
  repositories, missing or disallowed licences, and genuinely abandoned crates
  when a maintained alternative exists.

- **github-deep-research** (`bytedance/deer-flow`)
  `npx skills add bytedance/deer-flow --skill github-deep-research -a claude-code`
  Progressive multi-round analysis. Round 1 is fast GitHub API data
  (summary, README, tree, commits, issues); later rounds add discovery and
  deeper investigation only as needed. Use it on the top 1–3 candidates,
  not every hit.

- **BeautifulRust** (`morganlinton/BeautifulRust`)
  `/plugin marketplace add morganlinton/BeautifulRust`
  then `/plugin install beautiful-rust@beautiful-rust`
  Core for writing and reviewing once a crate is chosen. Idiomatic
  patterns, review with citations and fixes, plus a tested clippy config.

- **rust-anything** (`erkamyaman/rust-anything`)
  Skills-only: `npx skills add erkamyaman/rust-anything -g -a claude-code`
  Full plugin (skill + MCP server):
  `/plugin marketplace add erkamyaman/rust-anything`
  then `/plugin install rust-anything@rust-anything`
  (requires the CLI on `PATH`: `cargo install rust-anything`, or
  `npm install -g rust-anything`).

  Owns the ground-truth loop for porting or migrating code from another
  language (TS/JS, Python, Go, C, Ruby, Java, Kotlin, PHP, C#, PowerShell,
  Swift) to Rust — `worth-it`, `record`/`diff`/`gate`, `whole-app`, and
  spec-first new CLIs (`new`/`spec check`). Keep it scoped to verification
  and migration workflow; let this file govern crate selection and
  `effective-rust` govern the Rust code you write.

## Workflow

This is a gate. Run it, pick, and go back to writing code. Trigger it both
**before writing** any non-trivial helper, utility, parser, protocol, retry
loop, data structure, or boilerplate abstraction, and **when touching existing
hand-rolled code** that a well-maintained, modern crate can cleanly supplant.

1. Search **lib.rs** (preferred) or crates.io / `cargo search`. Also glance
   at **blessed.rs** when the need is a common category. If
   `already-exists.md` already names a crate for this need, start there.
   Prefer modern, idiomatic crates over legacy ones when both fit (for
   example, `jiff`/`time` over `chrono`, `winnow` over hand-written parsers).
2. Use **actionbook/rust-skills** (`/crate-info`, `rust-learner`, or
   `/docs`) for current version and docs signals. Otherwise `cargo info`.
3. Run **rust-crate-discovery** on the shortlist for scored evaluation and
   red-flag checks, applying the liberal-adoption interpretation above. Keep
   the shortlist small (a handful of names), and include promising newer or
   niche crates — do not drop them solely for low download counts.
4. Use **github-deep-research** on the top 1–3 (early rounds give useful
   depth quickly; full rounds stay focused). Do not open this on every
   search hit.
5. Read the crate's **docs.rs** page at the version you intend to pin.
   Never guess method names or signatures.
6. Check **RustSec** and the crate's maintenance signals (recent commits,
   bus factor, licence). Also check MSRV against the project's
   `rust-version`, transitive size (`cargo tree -p <crate>`), and whether
   the project uses `default-features = false`.
7. Once chosen, implement and review with **BeautifulRust**,
   **actionbook/rust-skills** (for deeper tracing), and the rest of this
   skill. Declare the dependency as `tooling.md` and `SKILL.md` already
   require: once in `[workspace.dependencies]`, `default-features = false`,
   only the features the crate uses.

Stop when one candidate clears maintenance, licence, MSRV, docs and
RustSec — and when it does, prefer adopting it over hand-rolling. "I will just
write a quick version" is a signal to run this lookup, not to skip it. Endless
comparison of near-equivalent crates is the same failure in the other
direction.

### Supplanting hand-rolled code (preserve behaviour)

When replacing existing hand-rolled code with a community crate's API:

- Check the crate's docs.rs contract against every edge case, ordering rule,
  default, and error semantic of the current implementation before deleting
  custom logic.
- Preserve the existing public API and observable behaviour (use a thin
  adapter or conversion impl when the crate's types or errors differ).
- Keep existing tests green and add targeted tests only for behaviour your
  adapter or integration owns (not for the dependency's internals).
- If the crate covers the core abstraction cleanly without matching one local
  invariant, wrap it thinly rather than keeping the hand-rolled engine.

## After you add it

Always state in your summary why you added a dependency (including what
hand-rolled code it prevented or replaced), which version you chose, and any
feature flags or MSRV implications. The Deliver checklist in `SKILL.md` still
applies.

## Refuse

- Picking a crate from download counts alone — or rejecting a modern,
  well-maintained, high-quality crate purely because it is newer, niche,
  pre-1.0, or below a download threshold.
- Adding a new crate when the workspace already depends on one that does
  the job.
- Calling a crate API from memory instead of its docs.rs page at the
  pinned version.
- Adopting a crate with an active RustSec advisory, no auditable source
  repository, or a licence `deny.toml` rejects.
- Running deep GitHub research, or scoring every hit, before a shortlist
  exists.
- Hand-rolling the helper because the lookup felt slower than typing.
- Replacing hand-rolled code with a crate API without preserving observable
  behaviour (edge cases, error semantics, public contract) and verifying it
  with tests.
