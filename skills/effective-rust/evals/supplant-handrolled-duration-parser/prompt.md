---
tags: [effective-rust, discovery]
max_turns: 40
timeout_seconds: 900
allowed_tools: [Read, Glob, Grep, Skill, Write, Edit, Bash, LSP]
---

The `sched` crate has a hand-rolled human-duration parser in `sched/src/lib.rs`. Refactor it to remove custom parsing code where a well-maintained community crate fits cleanly, while preserving the public API, error semantics, and all existing behaviour and tests.

Input files: sched/Cargo.toml, sched/src/lib.rs
