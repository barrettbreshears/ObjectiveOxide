# Configuration and private bindings (OOX-76)

[Shared sources and scope](README.md) · [Native store](../native-configuration.md)
· [Private snapshots](../scalar-private-secrets.md)

The manifest names `harnesses/runtime-conformance-host-capabilities.ooxh`.
It reads one public key. Use the checks below for mutation and authority.

| Protocol | Declared selectors | Actual dispatch and limits | Next |
| --- | --- | --- | --- |
| `ConfigStore` | `get:`, `has:` | `Config.get` fails for an absent key. `Config.has` returns false for absence and true for an empty value. Both reject declared private and reserved credential keys. | OOX-92 |
| `ConfigStore` | `set:` | The declaration omits the value. `Config.set` takes two strings. It refuses credential keys and writes under `session.`, `csrf.` and `payment.`. Test replacement at capacity. | OOX-92 |
| `SecretStore` | `get:`, `require:` | There is no public Secret.get dispatch. `Secret.bound` reports a declaration even when the value is missing. `Secret.require` returns the private value or fails without a public fallback. | OOX-93 |
| `HarnessProfile` | `activate:`, `active` | Rust implements `Harness.activate` and `Harness.name`. Activation preserves private and trusted policy and refuses conflicting settings. The type checker says Unit for activation, while both reference dispatchers return a string. No direct native or scalar activation. | OOX-92 |
| `SessionFactory` | `issue:`, `issueRole:role:`, `csrf:` | `Session.issue`, `Session.issueRole`, `Session.csrf` consume trusted keys, TTLs, time and fresh identifiers. Exercise expiry and unavailable grants. | OOX-111 |
| `SessionFactory` | `subject:`, `role:`, `hasRole:role:`, `validateCsrf:token:` | `Session.subject`, `Session.role`, `Session.hasRole`, `Session.validateCsrf` require verified claims, the configured key and the appropriate session binding. | OOX-111 |
| `PaymentWebhookVerifier` | `verifyWebhook:signature:`, `verifyWebhookAt:signature:timestamp:` | `Payment.verifyWebhook` and `Payment.verifyWebhookAt` use the webhook key. The timestamped path also applies a freshness window. | OOX-112 |
| `PaymentWebhookVerifier` | `checkoutRedirect:`, `createCheckout:amount:successPath:cancelPath:` | `Payment.checkoutRedirect` restricts the configured HTTPS origin. `Payment.createCheckout` needs a separate provider secret and outbound request. Check missing credentials with fixtures. | OOX-93, OOX-101 |

## Ownership and boundaries

1. In [main.rs](../../bootstrap/engine/src/main.rs),
   `package_configuration_metadata` passes indices, scopes and keys to
   [NativePackageConfiguration](../../runtime/package-configuration.oox).
   Its overlay resolves base and selected profile settings and secret references
   separately. It rejects unknown scopes and profiles, invalid indices, records
   above 65,536 bytes and more than 4,096 rows. OOX-92 should run this existing
   policy on the native command path. See `package_configuration_selection_bounds_refusal_and_recovery`.
2. Rust validates the returned indices before `resolve_secrets` looks up only
   effective references. Missing variables remain declared and non-UTF-8
   values fail. The staged serve file grants exercise a different input path.
   OOX-93 should test broker isolation with `package_secret_lookup_waits_for_profile_validation`
   and `scripts/native-serve-secret-smoke.mjs`.
3. Both Rust dispatchers enforce public access. ScalarVm clones per-execution
   settings and secret seeds with defaults of 1,024 public and 256 private
   bindings, each store limited to 65,536 characters including framing.
   Generated C implements the five Config and Secret calls with a shared
   256-binding, 8,388,608-byte grant limit. Compare refusal, recovery and
   collection with `native_configuration_set_preserves_authority_limits_and_owned_roots`
   and `private_secret_native_grants_are_private_bounded_and_fail_closed`.
4. Rust still dispatches authentication builtins. Qualify the existing language
   policies in `runtime/session-authority.oox` and `runtime/webhook-authority.oox`
   through normal calls. See `session_authority_language_compiler_uses_private_providers_and_native_grants`,
   `webhook_authority_language_compiler_native_private_grants` and
   `payment_checkout_redirect_vm_matches_source_policy_validation_and_recovery`.

## Platform evidence

On macOS arm64, four harness checks and six Rust tests passed, including
sanitized native profile selection. Linux and the ordinary native CLI broker
remain unverified for these inputs.

```sh
./bin/oox harness harnesses/runtime-configuration.ooxh harnesses/runtime-private-secrets.ooxh
RUST_MIN_STACK=16777216 cargo test --locked --manifest-path bootstrap/engine/Cargo.toml --lib -- native_configuration_set_preserves_authority_limits_and_owned_roots package_configuration_selection_ private_secret_explicit_access_and_harness_activation_preserve_authority config_has_source_vm_presence_privacy_and_recovery
```
