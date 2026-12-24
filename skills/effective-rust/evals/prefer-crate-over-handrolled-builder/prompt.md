---
tags: [effective-rust, discovery]
max_turns: 40
timeout_seconds: 900
allowed_tools: [Read, Glob, Grep, Skill, Write, Edit, Bash, LSP]
---

In the `clientcfg` crate, add a builder API for `ClientConfig` so callers must provide `endpoint` and `service`, and can optionally override `timeout_ms`, `max_retries`, `user_agent`, `follow_redirects`, and `tls_verify` with sensible defaults. Keep validation that rejects an empty `endpoint` or `service`. Add tests.

Input files: clientcfg/Cargo.toml, clientcfg/src/lib.rs
