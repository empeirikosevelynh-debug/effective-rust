# Crate discovery and evaluation

Use this file when `std`/`core`/`alloc` and the current workspace (including
dependencies already in `Cargo.toml`) do not provide what you need. Prefer
the established ecosystem over a hand-rolled helper. Adding a crate is a
visible decision, not a research project: take fast signals first, go deeper
only on a shortlist, and stop at the first crate that is maintained,
documented, licensed for the project, and free of active advisories.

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

## Workflow

This is a gate. Run it, pick, and go back to writing code.

1. Search **lib.rs** (preferred) or crates.io / `cargo search`. Also glance
   at **blessed.rs** when the need is a common category. If
   `already-exists.md` already names a crate for this need, start there.
2. Use **actionbook/rust-skills** (`/crate-info`, `rust-learner`, or
   `/docs`) for current version and docs signals. Otherwise `cargo info`.
3. Run **rust-crate-discovery** on the shortlist for scored evaluation and
   red-flag checks. Keep the shortlist small (a handful of names).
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
RustSec. "I will just write a quick version" is a signal to run this
lookup, not to skip it. Endless comparison of near-equivalent crates is
the same failure in the other direction.

## After you add it

Always state in your summary why you added a dependency, which version you
chose, and any feature flags or MSRV implications. The Deliver checklist in
`SKILL.md` still applies.

## Refuse

- Picking a crate from download counts alone.
- Adding a new crate when the workspace already depends on one that does
  the job.
- Calling a crate API from memory instead of its docs.rs page at the
  pinned version.
- Adopting a crate with an active RustSec advisory, or with a licence
  `deny.toml` rejects.
- Running deep GitHub research, or scoring every hit, before a shortlist
  exists.
- Hand-rolling the helper because the lookup felt slower than typing.
