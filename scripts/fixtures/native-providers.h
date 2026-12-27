// Explicitly linked by the native application audit only. This adapter has no
// persistent storage, outbound client, live model, or payment authority. Its
// request, model and peer inputs come from the test process. All callbacks,
// registration code, SQL, output and state transitions run in the application.
enum {
    FX_JOB = 40, FX_REQUEST, FX_RESPONSE, FX_API, FX_TOOL, FX_PEER,
    FX_TEXT_MODEL, FX_IMAGE_MODEL, FX_EMBED_MODEL, FX_DATABASE
};
typedef struct { V name, status, result, callback; int worker; } FixtureJob;
typedef struct { V name, value; } FixturePair;
typedef struct { V method, path, callback; } FixtureRoute;
static struct {
    V options, active_model, body, mime;
    int status;
    FixtureJob jobs[32];
    FixtureRoute routes[64];
    FixturePair tools[32], peers[32];
    unsigned job_count, route_count, tool_count, peer_count;
} fx;

static V fx_text(const char *s) { return host_span((unsigned char *)s, strlen(s)); }
static int fx_eq(V a, V b) { return boolean(equal(string(a), string(b))); }
static V fx_option(const char *key) { return json_get(fx.options, fx_text(key), 3); }
static void fx_expect(V actual, const char *key) {
    if (!fx_eq(actual, fx_option(key))) die("ungranted fixture input");
}

static void provider_start(int *n, char ***v) {
    if (*n < 3 || strcmp((*v)[1], "--provider-fixture")) die("provider fixture required");
    V request = argument((*v)[2]);
    if (request.length > 16384) die("provider fixture too large");
    fx.options = json_parse_document(request);
    if (fx.options.kind != 8) die("provider fixture must be an object");
    *n -= 2;
    *v += 2;
}

// The generated collector also needs to see values held across callbacks.
static void provider_mark(void) {
    mark_value(fx.options);
    mark_value(fx.active_model);
    mark_value(fx.body);
    mark_value(fx.mime);
    for (unsigned i = 0; i < fx.job_count; i++) {
        FixtureJob *j = &fx.jobs[i];
        mark_value(j->name);
        mark_value(j->status);
        mark_value(j->result);
        mark_value(j->callback);
    }
    for (unsigned i = 0; i < fx.route_count; i++) {
        mark_value(fx.routes[i].path);
        mark_value(fx.routes[i].callback);
    }
    for (unsigned i = 0; i < fx.tool_count; i++) {
        mark_value(fx.tools[i].name);
        mark_value(fx.tools[i].value);
    }
    for (unsigned i = 0; i < fx.peer_count; i++) {
        mark_value(fx.peers[i].name);
        mark_value(fx.peers[i].value);
    }
}

static int fx_index(int64_t id, unsigned count) {
    if (id <= 0 || id > count) die("invalid fixture handle");
    return (int)id - 1;
}

static V fx_callback(V fn, V input) {
    V a[] = {fn, fn, input};
    return invoke_as(a, input.kind ? 3 : 2);
}

static void fx_delegate(V target, const char *name, int n, V x, V y, V z) {
    int slot = provider_slot(name);
    if (slot < 0 || target.kind != 4) die("missing fixture delegate");
    V a[4] = {x, y, z};
    (void)message(target, (unsigned)slot, a, n);
}

static V fx_start_job(V name, int worker) {
    if (fx.job_count == 32) die("fixture job limit exceeded");
    fx.jobs[fx.job_count++] = (FixtureJob){string(name), fx_text("pending"), fx_text(""), val(0,0), worker};
    return val(FX_JOB, fx.job_count);
}

static FixtureJob *fx_job(int64_t id) { return &fx.jobs[fx_index(id, fx.job_count)]; }
static int fx_pending(FixtureJob *j) { return fx_eq(j->status, fx_text("pending")); }
static V fx_finish_job(int64_t id, const char *status, V result) {
    FixtureJob *j = fx_job(id);
    if (!fx_pending(j)) die("fixture job already terminal");
    j->result = string(result);
    j->status = fx_text(status);
    if (j->callback.kind) (void)fx_callback(j->callback, val(FX_JOB, id));
    return j->status;
}

// Worker completion is deterministic. A model is never contacted by a test.
static V fx_complete_model(int64_t id) {
    if (!fx_job(id)->worker) die("manual job cannot be awaited in fixture");
    if (boolean(json_has(fx.options, fx_text("modelError"))))
        return fx_finish_job(id, "failed", fx_option("modelError"));
    return fx_finish_job(id, "complete", fx_option("modelResult"));
}

static V fx_register(FixturePair *pairs, unsigned *count, int kind, V name, V value) {
    if (!string(name).length || *count >= 32) die("invalid fixture registration");
    for (unsigned i = 0; i < *count; ++i) {
        if (fx_eq(name, pairs[i].name)) die("duplicate fixture registration");
    }
    pairs[(*count)++] = (FixturePair){name, value};
    return val(kind, *count);
}

static V fx_find(FixturePair *pairs, unsigned count, int kind, V name) {
    for (unsigned i = 0; i < count; ++i)
        if (fx_eq(name, pairs[i].name)) return val(kind, i+1);
    die("unknown fixture registration");
    return val(0,0);
}

static V fx_names(FixturePair *pairs, unsigned count) {
    V joined = fx_text("");
    Frame roots = {0};
    enter(&roots, &joined);
    roots.arity = 1;
    for (unsigned i = 0; i < count; i++) {
        if (i) joined = concat(joined, fx_text(","));
        joined = concat(joined, pairs[i].name);
    }
    active = roots.parent;
    return joined;
}

static V fx_model(int kind, V name) {
    V list = fx_option(kind == FX_TEXT_MODEL ? "textModels" : kind == FX_IMAGE_MODEL ? "imageModels" : "embeddingModels");
    if (!string(name).length) die("missing fixture model name");
    size_t start = 0;
    for (size_t i = 0; i <= list.length; i++) {
        tick();
        if (i == list.length || list.bytes[i] == ',') {
            if (i-start == name.length && !memcmp(list.bytes+start, name.bytes, name.length))
                return val(kind, 1);
            start = i+1;
        }
    }
    die("model not in fixture registry");
    return val(0,0);
}

// Save into a bounded memory sink and compare every decoded byte with the
// supplied fixture. No application path is ever opened for writing.
static V fx_upload(V encoded, V path, V delegate) {
    fx_expect(path, "uploadPath");
    V expected = fx_option("uploadBytes"), unit = val(0,0);
    if (string(encoded).length % 4 || encoded.length > 16384) die("invalid fixture upload length");
    if (delegate.kind) fx_delegate(delegate, "uploadStarted:", 1, path, unit, unit);
    const char *alphabet = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    unsigned bits = 0, count = 0, padding = 0, written = 0;
    unsigned char sink[12288];
    for (size_t i = 0; i < encoded.length; i++) {
        tick();
        int c = encoded.bytes[i];
        if (c == '=') { if (++padding > 2) die("invalid base64 padding"); continue; }
        const char *p = strchr(alphabet, c);
        if (!c || !p || padding) die("invalid base64 input");
        bits = (bits << 6) | (unsigned)(p-alphabet);
        count += 6;
        if (count >= 8) {
            count -= 8;
            sink[written++] = (unsigned char)(bits >> count);
        }
    }
    if (count != padding*2 || (bits & ((1u << count)-1))) die("invalid base64 tail");
    if (written != expected.length || memcmp(sink, expected.bytes, written)) die("fixture upload bytes differ");
    if (delegate.kind) {
        fx_delegate(delegate, "uploadProgress:total:", 2, val(1,written), val(1,written), unit);
        fx_delegate(delegate, "uploadFinished:", 1, path, unit, unit);
    }
    return path;
}

static V fx_response(int64_t status, V mime, V body) {
    if (status < 100 || status > 599) die("invalid fixture response status");
    fx.status = (int)status;
    fx.mime = string(mime);
    fx.body = string(body);
    return val(FX_RESPONSE, 1);
}

static V fx_route(const char *method, V path, V callback) {
    if (callback.kind != 10 || fx.route_count == 64) die("invalid fixture route");
    V verb = fx_text(method);
    for (unsigned i=0; i < fx.route_count; i++) {
        FixtureRoute *r = &fx.routes[i];
        if (fx_eq(r->method, verb) && fx_eq(r->path, path)) die("duplicate fixture route");
    }
    fx.routes[fx.route_count++] = (FixtureRoute){verb,string(path),callback};
    return val(0,0);
}

// Exercise the registered handler in process. TCP wire behavior is tested
// separately by the server harness; only an ephemeral loopback grant is used.
static V fx_dispatch(V port) {
    if (number(port) != number(json_get(fx.options, fx_text("port"), 1))) die("fixture port mismatch");
    if (number(tcp_port()) <= 0) die("missing fixture listener");
    tcp_stop_listener();
    V method = fx_option("method"), path = fx_option("path");
    for (unsigned i=0; i < fx.route_count; i++) {
        FixtureRoute *r = &fx.routes[i];
        if (!fx_eq(r->method, method) || !fx_eq(r->path, path)) continue;
        V args[1];
        int slot = provider_slot("signature");
        if (slot < 0) die("missing handler signature");
        V signature = message(r->callback, (unsigned)slot, args, 0);
        V params = json_get(json_parse_document(signature), fx_text("parameters"), 3);
        if (params.length && !fx_eq(params, fx_text("Request"))) die("invalid fixture handler parameters");
        V response = fx_callback(r->callback, params.length ? val(FX_REQUEST,1) : val(0,0));
        if (response.kind != FX_RESPONSE || !fx.status) die("invalid fixture handler result");
        print_value(val(1,fx.status));
        print_value(fx.mime);
        print_value(fx.body);
        return val(0,0);
    }
    die("fixture route absent");
    return val(0,0);
}

#ifdef OOX_FIXTURE_SQLITE
#include "native-provider-sqlite.h"
#endif

#define FX_MATCH(name,arity) (n == (arity) && !strcmp(op, (name)))

static V provider_call(const char *op, V *a, int n) {
    V unit = val(0,0);
    if (FX_MATCH("Job.start",1)) return fx_start_job(a[0],0);
    if (n == 1 && !strncmp(op, "Job.", 4)) {
        int64_t id = number(a[0]);
        FixtureJob *j = fx_job(id);
        if (FX_MATCH("Job.await",1)) return fx_pending(j) ? fx_complete_model(id) : j->status;
        if (FX_MATCH("Job.status",1)) return j->status;
        if (FX_MATCH("Job.cancel",1)) return fx_finish_job(id, "canceled", fx_text(""));
        if (FX_MATCH("Job.result",1)) return j->result;
        if (FX_MATCH("Job.progress",1)) return val(1, fx_pending(j) ? 0 : 100);
        if (FX_MATCH("Job.stage",1)) return fx_text(fx_pending(j) ? "queued" : "finished");
    }
    if (FX_MATCH("Tool.register",2)) {
        if (a[1].kind != 10) die("expected tool function");
        return fx_register(fx.tools, &fx.tool_count, FX_TOOL, a[0], a[1]);
    }
    if (FX_MATCH("Tool.available",0)) return fx_names(fx.tools, fx.tool_count);
    if (FX_MATCH("Tool.named",1)) return fx_find(fx.tools, fx.tool_count, FX_TOOL, a[0]);
    if (FX_MATCH("Service.advertise",2)) {
        fx_expect(a[1], "peerAddress");
        return fx_register(fx.peers, &fx.peer_count, FX_PEER, a[0], a[1]);
    }
    if (FX_MATCH("Service.peers",0)) return fx_names(fx.peers, fx.peer_count);
    if (FX_MATCH("Service.discover",1)) return fx_find(fx.peers, fx.peer_count, FX_PEER, a[0]);
    if (FX_MATCH("Media.saveBase64",2)) return fx_upload(a[0], a[1], unit);
    if (FX_MATCH("Media.saveBase64WithDelegate",3)) return fx_upload(a[0], a[1], a[2]);
    if (FX_MATCH("Media.mime",1)) {
        fx_expect(a[0], "assetPath");
        return fx_option("assetMime");
    }
    if (FX_MATCH("Model.available",0)) return fx_option("textModels");
    if (FX_MATCH("ImageModel.available",0)) return fx_option("imageModels");
    if (FX_MATCH("EmbeddingModel.available",0)) return fx_option("embeddingModels");
    if (FX_MATCH("Model.use",1)) {
        (void)fx_model(FX_TEXT_MODEL, a[0]);
        return fx.active_model = a[0];
    }
    if (FX_MATCH("Model.active",0)) return string(fx.active_model);
    if (FX_MATCH("Model.require",1)) return fx_model(FX_TEXT_MODEL, a[0]);
    if (FX_MATCH("EmbeddingModel.require",1)) return fx_model(FX_EMBED_MODEL, a[0]);
    if (FX_MATCH("ImageModel.require",1)) return fx_model(FX_IMAGE_MODEL, a[0]);
    if (FX_MATCH("ImageModel.native",0)) return fx_model(FX_IMAGE_MODEL, fx_option("defaultImageModel"));
    if (FX_MATCH("Api.new",0)) return val(FX_API,1);
    if (FX_MATCH("Response.json",1)) return fx_response(200,fx_text("application/json"),a[0]);
    if (FX_MATCH("Response.text",1)) return fx_response(200,fx_text("text/plain; charset=utf-8"),a[0]);
    if (FX_MATCH("Response.html",1)) return fx_response(200,fx_text("text/html; charset=utf-8"),a[0]);
    if (FX_MATCH("Response.status",2)) return fx_response(number(a[0]),fx_text("text/plain; charset=utf-8"),a[1]);
    if (FX_MATCH("Response.file",2)) {
        fx_expect(a[0], "assetPath");
        return fx_response(200, a[1], fx_option("assetBytes"));
    }
#ifdef OOX_FIXTURE_SQLITE
    if (FX_MATCH("Database.open",1)) return fx_open_database(a[0]);
#endif
    die("operation not granted by fixture provider");
    return unit;
}

static V provider_message(const char *op, V receiver, unsigned selector, V *a, int n) {
    if (receiver.kind < FX_JOB) return message(receiver, selector, a, n);
    V unit = val(0,0);
    if (receiver.kind == FX_JOB) {
        FixtureJob *j = fx_job(receiver.number);
        if (FX_MATCH("id",0)) return val(1,receiver.number);
        if (FX_MATCH("name",0)) return j->name;
        if (FX_MATCH("status",0)) return j->status;
        if (FX_MATCH("result",0)) return j->result;
        if (FX_MATCH("onComplete:",1)) {
            if (a[0].kind != 10) die("expected job callback");
            j->callback = a[0];
            return unit;
        }
        if (FX_MATCH("finish:",1)) {
            (void)fx_finish_job(receiver.number, "complete", a[0]);
            return unit;
        }
    }
    if (receiver.kind == FX_TOOL) {
        FixturePair *tool = &fx.tools[fx_index(receiver.number, fx.tool_count)];
        if (FX_MATCH("name",0)) return tool->name;
        if (FX_MATCH("invoke:",1)) return fx_callback(tool->value, string(a[0]));
    }
    if (receiver.kind == FX_PEER) {
        FixturePair *peer = &fx.peers[fx_index(receiver.number, fx.peer_count)];
        if (FX_MATCH("name",0)) return peer->name;
        if (FX_MATCH("address",0)) return peer->value;
        if (FX_MATCH("routeJob:body:retries:delegate:",4)) {
            fx_expect(a[0], "peerJob");
            fx_expect(a[1], "peerBody");
            if (number(a[2]) != 0) die("retries not granted by fixture");
            fx_delegate(a[3], "peerAccepted:job:", 2, peer->value, a[0], unit);
            if (boolean(json_has(fx.options, fx_text("peerError"))))
                fx_delegate(a[3], "peerFailed:job:error:", 3, peer->value, a[0], fx_option("peerError"));
            else
                fx_delegate(a[3], "peerCompleted:job:result:", 3, peer->value, a[0], fx_option("peerResult"));
            return unit;
        }
    }
    if (receiver.kind == FX_TEXT_MODEL && FX_MATCH("completeJob:",1)) {
        fx_expect(a[0], "textInput");
        return fx_start_job(fx_text("text-completion"),1);
    }
    if (receiver.kind == FX_EMBED_MODEL && FX_MATCH("embedJob:",1)) {
        fx_expect(a[0], "embeddingInput");
        return fx_start_job(fx_text("embedding"),1);
    }
    if (receiver.kind == FX_IMAGE_MODEL && (FX_MATCH("enqueue:",1) || FX_MATCH("generateJob:delegate:",2))) {
        fx_expect(a[0], "imageInput");
        V job = fx_start_job(fx_text("image-generation"),1);
        if (n == 2) {
            V id = val(1,job.number);
            fx_delegate(a[1], "imageJobStarted:", 1, id, unit, unit);
            fx_delegate(a[1], "imageJobProgress:stage:", 2, id, fx_text("validating"), unit);
            fx_delegate(a[1], "imageJobProgress:stage:", 2, id, fx_text("generating"), unit);
            V status = fx_complete_model(job.number);
            fx_delegate(a[1], "imageJobFinished:status:", 2, id, status, unit);
        }
        return job;
    }
    if (receiver.kind == FX_API) {
        if (FX_MATCH("get:use:",2)) return fx_route("GET", a[0], a[1]);
        if (FX_MATCH("post:use:",2)) return fx_route("POST", a[0], a[1]);
        if (FX_MATCH("listen:",1)) return fx_dispatch(a[0]);
    }
    if (receiver.kind == FX_REQUEST) {
        if (FX_MATCH("form:",1)) return json_get(fx.options, concat(fx_text("form."),a[0]), 3);
        if (FX_MATCH("body",0)) return fx_option("body");
    }
#ifdef OOX_FIXTURE_SQLITE
    if (receiver.kind == FX_DATABASE) return fx_database_message(op, receiver, a, n);
#endif
    die("selector not granted by fixture provider");
    return unit;
}
#undef FX_MATCH
