# Security Policy

Objective Oxide is experimental and should not be treated as production-ready
for untrusted workloads yet.

## Reporting Vulnerabilities

Keep suspected vulnerabilities out of issues and pull requests. Use
[Report a vulnerability](https://github.com/barrettbreshears/ObjectiveOxide/security/advisories/new)
when available. If the form is unavailable, ask @barrettbreshears for a private
channel without describing the issue publicly.

Please include the following in your private report.

- Affected commit, version, or branch.
- Steps to reproduce.
- Expected impact.
- Any known workaround.

If the issue involves secrets, credentials, local model paths, payment
webhooks, database access, or network confinement, do not include live secrets
in the report.

## Current Security Posture

The repository includes early runtime support for HTTP, media, local model
execution, jobs, database access, and payment-boundary examples. These areas
are still under active design and require careful review before production use.
