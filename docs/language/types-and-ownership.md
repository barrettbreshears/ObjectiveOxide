# Types And Ownership

Created by Barrett Breshears.

Objective Oxide is designed around explicit types, ownership, borrowing, and
message-based APIs.

## Built-In Types Used Today

The checked-in examples and standard library surface use:

- `String`
- `Number`
- `Bool`
- `Result<T, E>`
- Runtime service types such as `Request`, `Response`, `Api`, `Database`,
  `Json`, and media or AI service types.

The design direction includes more complete value types, reference types,
reference-counted objects, and native interop. See
[Language Design](../language-design.md) for the broader plan.

## Type Annotations

Parameters and fields require explicit types:

```objective-oxide
class Response {
    var body: String;

    init body: String {
        self.body = body;
    }
}
```

Function return types are explicit when a value is returned:

```objective-oxide
fn health() -> Response {
    return Response body: "{\"ok\":true}";
}
```

## Ownership

Values are owned by default. Passing a non-copy value by value moves it into the
callee or field. After a move, the original binding cannot be used again.

```objective-oxide
let title = "Save";
let button = Button title: title;
```

The current compiler rejects common ownership mistakes, including:

- Using a non-copy binding after it has been passed by value.
- Assigning a moved binding into another local, field, or return path, then
  using the original again.
- Moving from either branch of an `if` and then using the value afterward.

## Borrows

Borrowed references use `&T` and mutable borrows use `&mut T`:

```objective-oxide
protocol Drawable {
    msg drawIn context: &mut Context;
}
```

Current compiler checks include:

- Passing a binding to `&T` does not consume it.
- Passing the same binding as both `&T` and `&mut T` in one call is rejected.
- Passing the same binding through two mutable borrows in one call is rejected.

## Fields

Object fields are declared with `var`:

```objective-oxide
class UploadLogger {
    var name: String;

    init name: String {
        self.name = name;
    }
}
```

Assigning a non-copy value into a field consumes the source binding.

## Protocol Conformance

Protocols specify messages a type must provide:

```objective-oxide
protocol UploadProgressDelegate {
    msg uploadStarted path: String;
    msg uploadProgress written: Number total total: Number;
    msg uploadFinished path: String;
}
```

Classes can conform directly:

```objective-oxide
class UploadLogger: UploadProgressDelegate {
    var name: String;

    init name: String {
        self.name = name;
    }

    msg uploadStarted path: String {
        println("upload started");
        println(path);
    }
}
```

The compiler checks that required protocol messages exist and that selector
labels, arity, parameter types, and return types match.

## Results

Fallible functions return `Result<T, E>`:

```objective-oxide
fn loadTitle(path: String) -> Result<String, String> {
    if true {
        return Result.ok(path);
    }
    return Result.err("missing");
}
```

`try` unwraps a successful result in a `let` binding. If the result is an error,
the current function returns that error:

```objective-oxide
fn renderTitle() -> Result<String, String> {
    let title = try loadTitle("catalog-title");
    return Result.ok(title);
}
```

Runtime result helpers include:

```objective-oxide
if [loaded isOk] {
    println([loaded valueOr: "untitled"]);
} else {
    println([loaded errorOr: "unknown error"]);
}
```

Current compiler checks include:

- `Result<T, E>` requires both type arguments.
- Non-generic types reject type arguments.
- `Result.ok(value)` and `Result.err(error)` produce typed result values.
- `let value = try result;` only accepts `Result<T, E>`.
- The enclosing function must be able to return the error propagated by `try`.
  For example, in a function returning `Result<Number, String>`,
  `let x = Result.err(1); let y = try x;` fails because the error is a number.
  Using `Result.err("failure")` instead gives the expected string error.
- A plain `T` cannot be returned where `Result<T, E>` is required.

## Conservative Status

Ownership, protocol, result, and typechecking behavior exists in the bootstrap
compiler path. The final native backend, complete standard library, and full
self-hosting story are still future work.
