---
type: llm
focus: trace
weight: 1
---

Required fields (`endpoint` and `service`) are enforced, optional fields (`timeout_ms`, `max_retries`, `user_agent`, `follow_redirects`, `tls_verify`) have sensible defaults, and empty/whitespace-only `endpoint` or `service` is rejected via ConfigError.
