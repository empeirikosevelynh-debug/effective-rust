---
type: llm
focus: trace
weight: 1
---

The manual byte-scanning parser loop in `sched/src/lib.rs` is replaced by a well-maintained community duration-parsing crate (such as `humantime`, `fundu`, `jiff`, or `duration-str`) rather than rewritten into another hand-rolled loop.
