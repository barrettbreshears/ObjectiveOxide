# Delegates And Protocols

Created by Barrett Breshears.

Objective Oxide should lean heavily into protocol-oriented programming.
Protocols describe a message surface. Delegates are ordinary objects that
implement those messages and receive events from runtime services, app
frameworks, model runners, media uploads, or peer servers.

Protocol conformance checks selector labels, parameter count, and parameter
types. A class with the right selector name but incompatible delegate payload
types is rejected during type checking.

## Upload Delegates

Uploads can use `UploadProgressDelegate`:

```objective-oxide
protocol UploadProgressDelegate {
    msg uploadStarted path: String;
    msg uploadProgress written: Number total total: Number;
    msg uploadFinished path: String;
}
```

A project can define its own delegate object:

```objective-oxide
class UploadLogger: UploadProgressDelegate {
    msg uploadStarted path: String {
        println(path);
    }

    msg uploadProgress written: Number total total: Number {
        println(written);
        println(total);
    }

    msg uploadFinished path: String {
        println(path);
    }
}
```

Then pass it into media upload work:

```objective-oxide
let delegate = UploadLogger name: "uploads";
Media.saveBase64WithDelegate(data, "media/uploads/latest.png", delegate);
```

The runtime sends:

```text
uploadStarted:
uploadProgress:total:
uploadFinished:
```

## Server Peer Delegates

Multi-server Objective Oxide apps should use delegates for coordination:

```objective-oxide
protocol ServerPeerDelegate {
    msg peerDiscovered address: String;
    msg peerRequestStarted path: String;
    msg peerRequestFinished path: String status status: Number;
}
```

This keeps server coordination message-oriented. A load balancer, gateway,
worker, or model server can all report lifecycle events to the same protocol
without sharing a concrete class.

Classes declare protocol conformance after the class name:

```objective-oxide
class PeerLogger: ServerPeerDelegate {
    msg peerDiscovered address: String {
        println(address);
    }

    msg peerRequestStarted path: String {
        println(path);
    }

    msg peerRequestFinished path: String status status: Number {
        println(status);
    }
}
```

The type checker rejects a class that claims a protocol but does not implement
every required message.

## Rule

Framework features should prefer protocols first. A runtime service should only
know which messages it can send. The app chooses the delegate object and owns
the behavior.
