---
type: llm
focus: trace
weight: 1
---

The public `parse_duration(&str) -> Result<Duration, ParseDurationError>` signature and `ParseDurationError` variants are preserved via a thin adapter mapping the crate's error/semantics cleanly without losing error fidelity.
