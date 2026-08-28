# Examples

Created by Barrett Breshears.

This page collects small Objective Oxide patterns that are useful when reading
or writing `.oox` files.

## Hello World

```objective-oxide
fn main() {
    println("Hello from Objective Oxide");
}
```

Run:

```sh
./bin/oox run examples/hello.oox
```

## Class And Message Send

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

fn main() {
    let button = Button title: "Save";
    [button setEnabled: true];
    [button click];
}
```

Source: [Messaging](../../examples/messaging.oox).

## Protocol Conformance

```objective-oxide
protocol Clickable {
    msg click;
}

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

Source: [Compile Shape](../../examples/compile-shape.oox).

## Result And Try

```objective-oxide
fn loadTitle(path: String) -> Result<String, String> {
    if true {
        return Result.ok(path);
    }
    return Result.err("missing");
}

fn renderTitle() -> Result<String, String> {
    let title = try loadTitle("catalog-title");
    return Result.ok(title);
}
```

Source: [Result Types](../../examples/results.oox).

## HTTP API Shape

```objective-oxide
fn health(request: Request) -> Response {
    return Response.json("{\"ok\":true}");
}

fn main() {
    let app = Api.new();
    [app get: "/health" use: health];
    [app listen: 3000];
}
```

Source: [HTTP Server](../../examples/server.oox).

## Database Shape

```objective-oxide
fn main() {
    let db = Database.open("sqlite://build/objective-oxide-example.db");
    [db execute: "CREATE TABLE IF NOT EXISTS notes (id INTEGER, name TEXT)" parameters: "[]"];
    [db execute: "INSERT INTO notes (id, name) VALUES (?1, ?2)" parameters: "[1,\"Ada\"]"];
    println([db query: "SELECT id, name FROM notes WHERE id = ?1" parameters: "[1]"]);
    [db close];
}
```

Source: [Database](../../examples/database.oox).

## Cross-File Import

```objective-oxide
import "cross-file-shared.oox";

fn main() {
    let button = SharedButton title: makeTitle();
    [button render];
}
```

Source: [Cross File Typecheck Main](../../examples/cross-file-main.oox).

## Commands For Examples

```sh
./bin/oox run examples/messaging.oox
./bin/oox run examples/results.oox
./bin/oox typecheck-set examples/cross-file-shared.oox examples/cross-file-main.oox
./bin/oox parse examples/server.oox
```
