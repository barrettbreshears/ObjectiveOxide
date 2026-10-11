# Granted Text Assets

Import `runtime/http-text-asset.oox` and return a bounded text asset from a
registered handler:

```oox
fn stylesheet(request: &HttpApplicationRequest) -> Response {
    let response = httpResponseGrantedText("site/style.css", "text/css; charset=utf-8", 65536);
    return [response withHeader: "X-Content-Type-Options" value: "nosniff"];
}
```

On native execution, explicitly grant its logical name with
`--source site/style.css /absolute/path/style.css`. The existing filesystem
provider snapshots granted regular UTF-8 files at startup; this helper does not
open arbitrary request-selected OS paths. Select constant asset names in
registered routes, never concatenate a request path into the asset name.
Compiler source grants and runtime asset grants are separate invocations.
Snapshots last for the process lifetime: editing or deleting a granted OS file
after startup does not change an active server's responses. Restarting with the
same grant reads the new contents. An existing file in the working directory
without a matching explicit logical grant still returns 404. Native TCP tests
exercise modification, deletion and ungranted-file denial in ordinary and
ASan/UBSan builds, then restart a server to check the refreshed snapshot.

The existing SourceFiles path policy rejects absolute, empty, dot-component,
colon, backslash and control-containing names before a File host call. A missing
grant returns an empty 404. A negative byte limit or unsafe path records a
Response error; an oversized asset clears its body and records a byte-limit
error. Normal application encoding converts those errors to the bounded empty
500 fallback. Error diagnostics are not copied into response bodies.

The byte limit is measured in UTF-8 bytes after reading the granted snapshot;
it is not a streaming or preallocation limit. Startup's existing aggregate
8 MiB snapshot limit still applies. HEAD uses normal application framing and
omits body bytes. MIME types are caller-selected and pass through normal header
validation; there is no extension-based inference.
The UTF-8 regression asset contains three Unicode scalar values (an accented
letter, a supplementary-plane emoji and a newline), totaling seven bytes. An
exact seven-byte asset/application limit accepts it; six bytes rejects it and
clears the body. GET emits those seven bytes with Content-Length 7; HEAD keeps
the same length without emitting the body. Native TCP acceptance also checks a
healthy request after the oversized-asset fallback in the same process.
Allow at least two application headers for Content-Type plus the example's
custom header. `[response withHeader: name value: value]` returns a snapshot,
validates one field within 8,192 UTF-8 bytes and preserves custom insertion order.
Normal response framing revalidates all stored fields against the application
header-count/head-byte limits, including directly mutated `fields`. Reserved
framing headers and CR/LF injection fail. Choose policy headers explicitly;
the helper does not automatically set cache, CSP or nosniff policy.

This supports small HTML, CSS, JavaScript and text assets in an explicit native
site. It does not implement Response.file factory syntax, binary/image files,
streaming, directories, hot reload, ranges, caching, native production Api
listener binding or arbitrary-code isolation. The Rust bootstrap filesystem
provider retains its existing behavior; native grants are the confinement
boundary verified here.
