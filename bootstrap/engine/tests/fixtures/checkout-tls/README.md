# Checkout TLS Fixtures

These are synthetic ECDSA P-256 test credentials, not deployment credentials.
`server-key.der` is an intentionally public, unencrypted PKCS8 test key.
Never use it outside local tests. The CA private key is not stored here.

The leaf has localhost and 127.0.0.1 SANs, serverAuth extended usage, and is
signed by the private test root. Certificates are valid from 2020-01-01 to
2040-01-01. Tests must be regenerated before expiry. No root is installed in
the operating-system trust store; the positive control trusts it only in its
own client configuration. The production checkout agent must reject it.

Regenerate with OpenSSL supporting `x509 -new`, `-not_before`, `-not_after`:
create fresh P-256 root and leaf keys, self-sign the root with CA:TRUE and
keyCertSign/cRLSign, sign a CA:FALSE leaf with digitalSignature, serverAuth,
and the SANs above. Export both certificates as DER and the leaf key with
`openssl pkcs8 -topk8 -nocrypt -outform DER`. Keep the root key out of the repo.
The test's trusted control validates that the chain and hostname actually work.
