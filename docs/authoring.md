# Authoring

Send `protocol_version` 1 and operation `plan_write`. The input contains
`spec_version` 0.3.0, documents, publication documentation,
`prior_managed_keys`, and `key_prefix`.

Publication documentation must contain non-empty `README.md` and `AGENTS.md`
sidecars. The result contains operations with relative keys and UTF-8 content
for puts. See the upstream Write Profile v1.3. The caller owns materialization.
