# Language Design

Created by Barrett Breshears.

For user-facing language documentation, start with the
[Language Guide](language/index.md). This page records the design direction and
current semantic intent.

Objective Oxide should feel like Objective-C when objects collaborate and like a
strict ownership language when data moves, borrows, or crosses concurrency
boundaries.

## File Extension

Source files use `.oox`.

## Message Sends

Objective Oxide keeps bracketed message sends:

```objective-oxide
[receiver doWork];
[receiver setTitle: "Build" color: Color.blue];
```

Keyword messages are part of the method name. This keeps APIs readable:

```objective-oxide
[window addSubview: button positioned: .center];
```

## Functions

Free functions use a compact systems-language form:

```objective-oxide
fn main() {
    println("Hello from Objective Oxide");
}
```

Named external labels are allowed when they improve call-site clarity:

```objective-oxide
fn move(view: &mut View, to point: Point) {
    [view setPosition: point];
}
```

## Ownership

Values are owned by default. Assignment or argument passing moves ownership
unless the type is explicitly copyable.

```objective-oxide
let title = String.from("Inbox");
let button = Button title: title;
// title is no longer usable here unless String is copied or cloned.
```

Borrowing uses explicit reference syntax:

```objective-oxide
fn draw(view: &View) {
    [view render];
}

fn update(view: &mut View) {
    [view setNeedsDisplay: true];
}
```

Rules:

- Any number of immutable borrows may exist at once.
- A mutable borrow must be unique.
- Borrowed values cannot outlive their owner.
- Moved values cannot be used again.

Current compiler enforcement:

- Passing an owned, non-copy value to a by-value function or message consumes
  that binding.
- Binding a non-copy value through `let next = value` consumes the original
  binding.
- Assigning a non-copy binding into another storage location, including object
  fields, consumes the source binding.
- Returning a non-copy binding consumes it for later statements in the same
  body.
- Using a consumed binding again is rejected.
- Passing a binding to `&T` does not consume it.
- Passing the same binding as both `&T` and `&mut T` in one call is rejected.
- Passing the same binding through two mutable borrows in one call is rejected.

## Classes

Classes define reference-oriented objects with message methods.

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
            [self sendAction];
        }
    }
}
```

The `msg` keyword marks methods that are invoked through message-send syntax.

## Control Flow

Conditionals require a `Bool` condition. An `else` branch is available for
explicit reject and recovery paths.

```objective-oxide
if webhookValid {
    return Response.json("{\"ok\":true}");
} else {
    return Response.json("{\"ok\":false}");
}
```

Ownership is conservative across conditionals: when either branch moves an
owned value, that value cannot be used after the conditional unless it is
assigned a replacement first.

## Strings

`String.concat` composes two borrowed strings and returns a new owned string.
The inputs remain usable after the call. Its output is capped at one mebibyte,
which keeps request and response construction bounded before HTTP limits apply.

```objective-oxide
let prefix = "{\"order\":\"";
let body = String.concat(String.concat(prefix, orderId), "\"}");
```

`Number.parse` accepts an integer string. `Number.parseOr` returns a supplied
fallback for malformed numeric input. `Number.isPositive` returns a `Bool` for
strictly positive values, which is useful when validating counts, amounts, and
other nonzero form values before a database operation.

```objective-oxide
let quantity = Number.parseOr([request form: "quantity"], 0);
if Number.isPositive(quantity) {
    return Response.json("{\"ok\":true}");
} else {
    return Response.status(400, "{\"error\":\"quantity must be greater than zero\"}");
}
```

## JSON

`Json.object` creates a JSON object. Its typed setters update that binding, and
`encode` produces canonical escaped JSON. Setter inputs are borrowed, so request
values remain usable after they are included in an API payload. Encoding is
capped at one mebibyte.

```objective-oxide
let payload = Json.object();
[payload setString: "orderId" value: orderId];
[payload setNumber: "quantity" value: quantity];
let body = [payload encode];
```

## Structs

Structs are value types.

```objective-oxide
struct Point {
    x: Float;
    y: Float;
}
```

## Protocols

Protocols describe message surfaces.

```objective-oxide
protocol Drawable {
    msg drawIn context: &mut Context;
}
```

A class or struct can conform:

```objective-oxide
impl Drawable for Button {
    msg drawIn context: &mut Context {
        // draw button
    }
}
```

## Error Handling

Fallible functions return `Result<T, E>`.

```objective-oxide
fn loadImage(path: &Path) -> Result<Image, IOError> {
    Image.load(path)
}
```

Message sends may also return results:

```objective-oxide
fn loadCard() -> Result<String, String> {
    let card = try fetchCard();
    return Result.ok(card);
}
```

`try` is currently supported in a binding of the form `let value = try result;`.
It unwraps the success branch. On an error branch, it returns that error from
the current function, which must itself return a compatible `Result<T, E>`.

Current compiler enforcement:

- `Result<T, E>` must declare both success and error type arguments.
- Type arguments are recursively checked.
- Non-generic types reject type arguments.
- `Result.ok(value)` produces a typed success result.
- `Result.err(error)` produces a typed error result.
- Results are runtime values. `[result isOk]` and `[result isErr]` branch safely, while `[result valueOr: fallback]` and `[result errorOr: fallback]` extract a typed branch with an explicit fallback.
- `let value = try result;` only accepts `Result<T, E>` and propagates its error branch through a compatible result-returning function.
- A plain `T` cannot be returned where `Result<T, E>` is required.

## Memory Model

Objective Oxide should support three primary ownership categories:

- `T`: uniquely owned value.
- `&T` / `&mut T`: borrowed reference.
- `Rc<T>` or `Arc<T>`: shared reference-counted object.

Classes may default to reference-counted allocation, but mutation still follows
borrow rules unless the type opts into interior mutability.

## Runtime Direction

The language should start with static dispatch where possible and add dynamic
message dispatch as an explicit feature:

```objective-oxide
let item: dyn Drawable = button;
[item drawIn: context];
```

This keeps ordinary code optimizable while preserving Objective-C-like
polymorphism when the programmer asks for it.
