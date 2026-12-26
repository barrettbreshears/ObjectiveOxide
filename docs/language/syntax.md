# Syntax

Created by Barrett Breshears.

Objective Oxide source files use the `.oox` extension.

## String literals

Use double quotes around UTF-8 text. The escapes `\n`, `\r` and `\t` produce a
newline, carriage return and tab. Use `\"` for a quote and `\\` for a backslash.
For any other escape the character following the backslash becomes literal.
For example, `"a\q"` prints `aq` and `"a\\q"` prints `a\q`.

## Functions

Functions use `fn`:

```objective-oxide
fn main() {
    println("Hello from Objective Oxide");
}
```

Return types use `->`:

```objective-oxide
fn health() -> Response {
    return Response.json("{\"ok\":true}");
}
```

Parameters are written as `name: Type`:

```objective-oxide
fn health(request: Request) -> Response {
    return Response.json("{\"ok\":true}");
}
```

## Variables

Create a local binding with `let`:

```objective-oxide
let response = health();
```

The current examples use immutable local bindings. Object fields use `var`.

## Classes

Classes define reference-oriented objects with fields, initializers, and message
methods:

```objective-oxide
class Button {
    var title: String;
    var enabled: Bool = true;

    init title: String {
        self.title = title;
    }

    msg setEnabled enabled: Bool {
        self.enabled = enabled;
    }

    msg click {
        if self.enabled {
            println("clicked");
        }
    }
}
```

Instantiate a class with its initializer labels:

```objective-oxide
let button = Button title: "Save";
```

## Message Methods

The `msg` keyword declares a method that is called with Objective-C-style
message syntax:

```objective-oxide
[button setEnabled: true];
[button click];
```

Multi-part messages use labels:

```objective-oxide
[peers peerRequestFinished: "/sync" status: 200];
```

In declarations, the first selector part is followed by the local parameter
name and type. Later selector parts include both a label and a local parameter:

```objective-oxide
msg uploadProgress written: Number total total: Number {
    println(written);
    println(total);
}
```

## Protocols

Protocols describe message surfaces:

```objective-oxide
protocol Clickable {
    msg click;
}
```

A class can declare protocol conformance in its header:

```objective-oxide
class Button: Clickable {
    var title: String;

    init title: String {
        self.title = title;
    }

    msg click {
        println("clicked");
    }
}
```

## Imports

Import another source file with a string path:

```objective-oxide
import "cross-file-shared.oox";
```

The examples use this for cross-file typechecking:

```objective-oxide
import "cross-file-shared.oox";

fn main() {
    let button = SharedButton title: makeTitle();
    [button render];
}
```

## Control Flow

`if` conditions must be `Bool`:

```objective-oxide
if [loaded isOk] {
    println([loaded valueOr: "untitled"]);
} else {
    println([loaded errorOr: "unknown error"]);
}
```

`while` is supported by the bootstrap compiler path and is used in compiler
fixtures.

## Return

Return explicitly with `return`:

```objective-oxide
fn health() -> Response {
    return Response.json("{\"ok\":true}");
}
```

## Strings

Strings use double quotes:

```objective-oxide
let message = "Hello from Objective Oxide";
```

Escape JSON or quote characters with backslashes:

```objective-oxide
return Response.json("{\"ok\":true}");
```

## Comments

Line comments use `//`:

```objective-oxide
// Create a response for the health endpoint.
fn health() -> Response {
    return Response.json("{\"ok\":true}");
}
```
