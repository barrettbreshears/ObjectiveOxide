// One private, in-memory SQLite store per application. The fixture locator
// authorizes identity only and is never interpreted as a path or a URI.
#include <sqlite3.h>

static sqlite3 *fx_database;
static int64_t fx_generation;

static int fx_sql_authorize(void *data, int op, const char *a, const char *b,
                            const char *database, const char *source) {
    (void)data; (void)a; (void)database; (void)source;
    switch (op) {
        case SQLITE_CREATE_TABLE: case SQLITE_CREATE_INDEX: case SQLITE_REINDEX:
        case SQLITE_READ: case SQLITE_SELECT: case SQLITE_INSERT:
        case SQLITE_DELETE: case SQLITE_UPDATE: return SQLITE_OK;
        case SQLITE_FUNCTION: return b && !strcmp(b,"length") ? SQLITE_OK : SQLITE_DENY;
        default: return SQLITE_DENY;
    }
}

static void fx_sql_cleanup(void) {
    if (!fx_database) return;
    sqlite3_stmt *s;
    while ((s = sqlite3_next_stmt(fx_database, NULL))) sqlite3_finalize(s);
    sqlite3_close(fx_database);
    fx_database = NULL;
}

static int fx_sql_step(void *user) { (void)user; tick(); return 0; }

static V fx_open_database(V locator) {
    fx_expect(locator, "database");
    if (!fx_database) {
        if (!fx_generation && atexit(fx_sql_cleanup)) die("fixture database cleanup unavailable");
        if (sqlite3_open(":memory:", &fx_database) != SQLITE_OK) die("fixture database unavailable");
        sqlite3_progress_handler(fx_database, 1, fx_sql_step, NULL);
        sqlite3_limit(fx_database, SQLITE_LIMIT_LENGTH, 65536);
        sqlite3_limit(fx_database, SQLITE_LIMIT_SQL_LENGTH, 65536);
        sqlite3_limit(fx_database, SQLITE_LIMIT_COLUMN, 64);
        sqlite3_limit(fx_database, SQLITE_LIMIT_ATTACHED, 0);
        sqlite3_limit(fx_database, SQLITE_LIMIT_VARIABLE_NUMBER, 64);
        if (sqlite3_exec(fx_database, "PRAGMA temp_store=MEMORY;PRAGMA foreign_keys=ON;PRAGMA max_page_count=1024;",
                         NULL, NULL, NULL) != SQLITE_OK ||
            sqlite3_set_authorizer(fx_database, fx_sql_authorize, NULL) != SQLITE_OK)
            die("fixture database confinement failed");
        fx_generation++;
    }
    return val(FX_DATABASE,fx_generation);
}

static V fx_sql_copy(const unsigned char *bytes, size_t length) {
    if (!bytes) die("invalid SQL text");
    unsigned char *out = reserve(length);
    memcpy(out, bytes, length);
    V text = span(out, length);
    valid_utf8(text);
    return text;
}

static V fx_database_message(const char *op, V receiver, V *a, int n) {
    if (!fx_database || receiver.number != fx_generation) die("fixture database closed");
    if (!strcmp(op, "close") && n == 0) { fx_sql_cleanup(); return val(0,0); }
    int migrate = !strcmp(op,"migrate:sql:");
    int query = !strcmp(op,"query:parameters:");
    if (n != 2 || (!migrate && !query && strcmp(op,"execute:parameters:"))) die("unsupported fixture SQL operation");
    V sql = string(a[migrate ? 1 : 0]);
    if (!sql.length || sql.length > 65536 || memchr(sql.bytes, 0, sql.length)) die("invalid fixture SQL source");
    if (migrate) {
        fx_expect(a[0], "migration");
        char text[65537];
        memcpy(text, sql.bytes, sql.length);
        text[sql.length] = 0;
        if (sqlite3_exec(fx_database, text, NULL, NULL, NULL) != SQLITE_OK) die("fixture migration failed");
        return val(0,0);
    }

    sqlite3_stmt *stmt = NULL;
    const char *tail = NULL;
    if (sqlite3_prepare_v2(fx_database, (const char *)sql.bytes, (int)sql.length, &stmt, &tail) != SQLITE_OK ||
        !stmt || tail != (const char *)sql.bytes+sql.length || (query && !sqlite3_stmt_readonly(stmt)))
        die("invalid fixture SQL statement");
    V roots[4] = {0};
    Frame frame = {0};
    enter(&frame, roots);
    frame.arity = 4;
    roots[0] = json_parse_document(a[1]);
    if (roots[0].kind != 9) die("fixture SQL requires array parameters");
    unsigned count = 0;
    for (unsigned i = json(roots[0])->head; i; i = json_entries[i].next) {
        tick();
        V p = json_entries[i].value;
        count++;
        int status = p.kind == 1 ? sqlite3_bind_int64(stmt, (int)count, p.number) :
                     p.kind == 3 ? sqlite3_bind_text(stmt, (int)count, (const char *)p.bytes, (int)p.length, SQLITE_TRANSIENT) :
                     SQLITE_MISMATCH;
        if (status != SQLITE_OK) die("invalid fixture SQL parameter");
    }
    if (count != (unsigned)sqlite3_bind_parameter_count(stmt)) die("incorrect fixture SQL parameter count");
    roots[1] = new_json(9);
    int status;
    while ((status = sqlite3_step(stmt)) == SQLITE_ROW) {
        if (!query) die("unexpected fixture SQL rows");
        roots[2] = new_json(8);
        for (int i = 0; i < sqlite3_column_count(stmt); ++i) {
            tick();
            const char *label = sqlite3_column_name(stmt,i);
            if (!label) die("invalid fixture SQL column");
            roots[3] = fx_sql_copy((const unsigned char *)label, strlen(label));
            int type = sqlite3_column_type(stmt,i);
            V value;
            if (type == SQLITE_INTEGER) value = val(1,sqlite3_column_int64(stmt,i));
            else if (type == SQLITE_TEXT) {
                const unsigned char *bytes = sqlite3_column_text(stmt, i);
                value = fx_sql_copy(bytes, (size_t)sqlite3_column_bytes(stmt,i));
            } else die("unsupported fixture SQL value");
            json_set(roots[2], roots[3], value, value.kind);
        }
        json_append(roots[1],roots[2],8);
    }
    if (sqlite3_finalize(stmt) != SQLITE_OK || status != SQLITE_DONE) die("fixture SQL execution failed");
    V result = query ? json_encode(roots[1]) : val(1,sqlite3_changes(fx_database));
    active = frame.parent;
    return result;
}
