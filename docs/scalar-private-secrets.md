# Language VM private secrets

`ScalarVm` implements `Secret.bound` and `Secret.require` against an explicit
private snapshot. Trusted callers seed it with `[vm secret: key value: value]`
or declare an unavailable binding with `[vm missingSecret: key]`. Child bytecode
cannot mutate this store. Parent secrets, environment variables and public
configuration are never inherited as private authority.

`Secret.bound` returns a Boolean indicating declaration, including unavailable
bindings. `Secret.require` returns the bound String (including an empty String),
or fails with `secret binding is unavailable`. Every declared private key also
refuses public `Config.get`, `Config.has` and `Config.set`, including custom keys
containing newline, NUL or Unicode. The four canonical credential names remain
reserved even without a private declaration.

The private seed uses StringSettings with default limits of 256 bindings and
65,536 characters. Internal record framing counts toward that budget. Trusted
callers can configure limits with `secretLimits:characters:`. Failed updates
preserve the previous binding. Each execution clones the seed, validates limits
before dispatch, and recovers after malformed calls or restored limits.

The configuration harness has 67 observations covering public configuration and
private declaration, empty/missing values, rotation, isolation, limits, argument
failures and recovery. Reference source and bytecode execution agree. The native
smoke runs the same language VM in optimized and address/undefined sanitizer
executables under the ordinary instruction budget, plus Boolean branch fixtures:
136 observations across four profiles.

This closes language dispatch, not the entire configuration family. Secure CLI
broker integration for explicit private snapshots, profile/platform conformance,
other runtime families and the zero-Rust default product remain open. No live
provider call, installation, deployment or persistent image export is authorized
by this local verification.
