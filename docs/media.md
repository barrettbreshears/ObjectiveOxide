# Media

Created by Barrett Breshears.

Objective Oxide can handle browser-uploaded media and serve media files from the
runtime.

## Upload Base64 Media

The browser can upload images, audio, or video as a data URL. Objective Oxide can
save that payload:

```objective-oxide
fn upload(request: Request) -> Response {
    let image = [request form: "image"];
    let path = Media.saveBase64(image, "media/uploads/latest.png");

    return Response.text(path);
}
```

`Media.saveBase64(data, path)` strips a `data:*/*;base64,` prefix if present,
decodes the payload, creates parent directories, and writes the file. Media
paths must stay under `media/`, data URLs must be base64 encoded, uploaded media
is capped at 12 MiB after decoding, and unsupported MIME types are rejected.

## Serve Media

```objective-oxide
fn latest(request: Request) -> Response {
    return Response.file("media/uploads/latest.png", Media.mime("media/uploads/latest.png"));
}
```

`Response.file(path, contentType)` returns a binary HTTP response for files under
`media/`.

Served apps also have a built-in confined media route:

```text
GET /media/<path>
```

Only files under `media/` are served.

`Media.mime(path)` recognizes common media extensions:

- images: `png`, `jpg`, `jpeg`, `gif`, `webp`, `svg`
- audio: `mp3`, `wav`, `ogg`
- video: `mp4`, `webm`, `mov`

## Example

```sh
./bin/oox run examples/media.oox
```

Then open:

```text
http://127.0.0.1:3001/media
```

## Image Generation

Generated images use the same storage path:

```objective-oxide
let image = [model generate: prompt];
```

Image generation returns JSON with `dataUrl`, `path`, `url`, and `mime`.
Queued image jobs write their result to `media/generated/` and report the same
shape through `Job.json(id)` and `GET /jobs/<id>/events`.
