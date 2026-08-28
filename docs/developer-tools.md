# Developer Tools

Created by Barrett Breshears.

Objective Oxide includes command-backed developer tools for starting projects,
checking source, formatting source, generating docs, exporting editor metadata,
generating package symbols, and serving stateful editor protocol requests.

## New Projects

Create a new app:

```sh
./bin/oox new my-app
```

The command creates:

- `oox.pkg`
- `src/main.oox`
- `harnesses/core.ooxh`
- `README.md`
- `bin/oox`

The generated app includes a `/healthz` route and a local profile with request,
media, job, stream, and retention limits.

The command refuses to write into a non-empty directory.

## Package Symbols

Generate a package symbol index:

```sh
./bin/oox symbols
```

The command writes:

```text
build/symbols/<name>-<version>.symbols.json
```

The index records package name, version, source count, symbol count, and source
locations for functions, classes, messages, and protocols.

Release manifests include the symbol index path, and release audits verify that
the index exists and matches package sources.

## Editor Metadata

Generate editor metadata:

```sh
./bin/oox lsp-info
```

The command writes:

```text
build/lsp/objective-oxide-lsp.json
```

The metadata records the language id, file extensions, command surface,
transport, document sync mode, diagnostics support, workspace diagnostics
support, formatting support, document symbol support, workspace symbol support,
definition support, hover support, completion support, completion ranking,
semantic token support, project template support, source count, and harness
count.

Release manifests include the editor metadata path, and release audits verify
that the metadata exists and matches the package.

## Editor Protocol

Run the editor protocol loop:

```sh
./bin/oox lsp --stdio
```

The command reads newline-delimited JSON requests from standard input, keeps
opened documents in memory, and writes one JSON response per line.

Open or update a document:

```json
{"id":"0","method":"didOpen","path":"src/main.oox","source":"fn main() { }"}
```

`didChange` also accepts a bounded range replacement for an already-open
document. Positions are one-based line and column values, and the end position
is exclusive:

```json
{"id":"0a","method":"didChange","path":"src/main.oox","startLine":1,"startColumn":1,"endLine":1,"endColumn":3,"text":"fn"}
```

Diagnostics request:

```json
{"id":"1","method":"diagnostics","path":"src/main.oox"}
```

Workspace diagnostics request:

```json
{"id":"2","method":"workspaceDiagnostics"}
```

Formatting request:

```json
{"id":"3","method":"formatting","path":"src/main.oox","source":"fn main(){println(\"hi\");}"}
```

Document symbols request:

```json
{"id":"4","method":"documentSymbols","path":"src/main.oox","source":"fn main() { }"}
```

Workspace symbols request:

```json
{"id":"5","method":"workspaceSymbols","query":"Model"}
```

Definition request:

```json
{"id":"6","method":"definition","path":"src/main.oox","line":1,"column":4}
```

Hover request:

```json
{"id":"7","method":"hover","path":"src/main.oox","line":1,"column":4}
```

Completion request:

```json
{"id":"8","method":"completion","path":"src/main.oox","line":1,"column":3}
```

Semantic tokens request:

```json
{"id":"9","method":"semanticTokens","path":"src/main.oox"}
```

Symbol, hover, completion, and definition responses include declaration detail.
Symbols and definitions also include path, line, and column fields.
Completion responses include a numeric `rank` field. Symbols rank ahead of
keywords, and exact or prefix matches increase the rank.

Supported methods:

- `didOpen`
- `didChange`
- `didClose`
- `diagnostics`
- `workspaceDiagnostics`
- `formatting`
- `documentSymbols`
- `workspaceSymbols`
- `definition`
- `hover`
- `completion`
- `semanticTokens`

## Project Checks

Run the core project checks:

```sh
./bin/oox fmt --check
./bin/oox typecheck
./bin/oox test
./bin/oox docs
```
