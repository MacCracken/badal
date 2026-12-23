# Security Policy

## Supported Versions

| Version | Supported |
|---------|-----------|
| 2.0.x   | Yes       |
| 1.x (the Rust crate) | No |

## Scope

Badal is a computation library with no network access and no file I/O. With `-D BADAL_LOGGING`
it reads one environment variable, `BADAL_LOG`. Relevant issues are reads or writes outside a
block, crashes, unbounded allocations or hangs reachable from public functions or deserialized
inputs (for example a `BadalAtmosphericState` or a soorat grid read from untrusted JSON), and
silently wrong results: any past 1 ulp of the exact value.

A caller vouches for the addresses and counts it passes, as in any Cyrius library.

## Reporting a Vulnerability

If you discover a security vulnerability in badal, please report it
responsibly through **GitHub Security Advisories**:

1. Go to the [Security tab](../../security/advisories) of this repository.
2. Click **"Report a vulnerability"**.
3. Fill in the details and submit.

**Do not open a public issue for security vulnerabilities.**

## Response Timeline

| Action | Target |
|---|---|
| Acknowledgement | Within **48 hours** |
| Initial assessment | Within **5 business days** |
| Fix for critical severity | Within **14 days** |
| Fix for high severity | Within **30 days** |
| Fix for moderate/low severity | Next scheduled release |

## Scope

This policy covers badal's bundles and their public functions. Vulnerabilities
in dependencies should be reported to the respective upstream projects (and
flagged here if they affect badal users).

## Disclosure

We follow coordinated disclosure. Once a fix is released, we will publish a
security advisory crediting the reporter (unless anonymity is requested).
