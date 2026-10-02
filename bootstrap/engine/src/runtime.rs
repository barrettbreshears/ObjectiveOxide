use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::env;
use std::fmt;
use std::fs;
use std::fs::{File, OpenOptions, TryLockError};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::rc::Rc;
use std::sync::{Mutex, MutexGuard, OnceLock, mpsc};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use hmac::{Hmac, Mac};
use postgres::{
    Client as PostgresClient, NoTls,
    types::{ToSql, Type},
};
use rand::RngCore;
use rusqlite::{
    Connection as SqliteConnection, DatabaseName, OptionalExtension, params_from_iter,
    types::{Value as SqliteValue, ValueRef},
};
use serde_json::{Map as JsonMap, Value as JsonValue};
use sha2::Sha256;
use ureq::{
    Agent,
    tls::{RootCerts, TlsConfig},
};

use crate::ast::*;
use crate::harness::load_harness_context;
use crate::lexer::{TokenKind, lex};
use crate::parser::Parser;

const MAX_REQUEST_BYTES: usize = 16 * 1024 * 1024;
const MAX_HEADER_BYTES: usize = 64 * 1024;
const MAX_MEDIA_BYTES: usize = 12 * 1024 * 1024;
const MAX_STRING_COMPOSITION_BYTES: usize = 8 * 1024 * 1024;
const MAX_TOKEN_BUFFER_BYTES: usize = 8 * 1024 * 1024;
// Bytecode calls recurse through the bootstrap VM's Rust frames. Keep ordinary
// execution below the smallest supported thread stack; compiler bootstrap uses
// its explicitly provisioned worker and a separately supplied limit.
const MAX_BYTECODE_CALL_DEPTH: usize = 16;
const MAX_BYTECODE_INSTRUCTIONS: usize = 50_000_000;
const MAX_SOURCE_CALL_DEPTH: usize = 256;
const MAX_SOURCE_STEPS: usize = 50_000_000;
const MAX_RUNTIME_EXECUTION_MS: usize = 30_000;
const MAX_COMPILER_EXECUTION_MS: usize = 300_000;
const MAX_RUNTIME_OUTPUT_BYTES: usize = 8 * 1024 * 1024;
const MAX_OUTBOUND_HTTP_BODY_BYTES: usize = 8 * 1024 * 1024;
const OUTBOUND_HTTP_TIMEOUT_MS: u64 = 15_000;
const MODEL_RETRY_ATTEMPTS: usize = 2;
const MAX_MODEL_RETRY_ATTEMPTS: usize = 3;
const MODEL_RETRY_BACKOFF_MS: u64 = 25;
const SERVER_READ_TIMEOUT_MS: usize = 15_000;
const SERVER_WRITE_TIMEOUT_MS: usize = 60_000;
const SERVER_RATE_LIMIT_REQUESTS: usize = 120;
const SERVER_RATE_LIMIT_WINDOW_MS: usize = 60_000;
const SERVER_RATE_LIMIT_BUCKETS: usize = 10_000;
const SERVER_PEER_HEALTH_TTL_MS: usize = 30_000;
const MAX_ACTIVE_JOBS: usize = 4;
const JOB_STREAM_TIMEOUT_MS: usize = 30_000;
const JOB_STREAM_HEARTBEAT_MS: usize = 5_000;
const IMAGE_JOB_TIMEOUT_MS: usize = 300_000;
const JOB_RETENTION_MS: usize = 86_400_000;
const JOB_PROGRESS_RETENTION_MS: usize = 3_600_000;
const JOB_LIST_LIMIT: usize = 50;
const JOB_LIST_MAX_LIMIT: usize = 200;
const JOB_ADMISSION_LOCK_TIMEOUT_MS: u64 = 5_000;
const MEDIA_ROOT: &str = "media";
const JOB_ROOT: &str = "build/runtime/jobs";
const PEER_ROOT: &str = "build/runtime/peers";
const AUDIT_ROOT: &str = "build/runtime/audit";
const HTTP_RESPONSE_SECURITY_HEADERS: &str = "X-Content-Type-Options: nosniff\r\nX-Frame-Options: DENY\r\nReferrer-Policy: no-referrer\r\nCross-Origin-Resource-Policy: same-origin\r\nContent-Security-Policy: default-src 'self'; base-uri 'self'; object-src 'none'; frame-ancestors 'none'; img-src 'self' data: blob:; connect-src 'self'; style-src 'self' 'unsafe-inline'; script-src 'self' 'unsafe-inline'\r\nPermissions-Policy: camera=(), microphone=(), geolocation=(), payment=(), usb=()\r\n";

#[derive(Debug, Clone, PartialEq)]
pub struct RuntimeError {
    pub message: String,
    pub stack: Vec<String>,
}

impl RuntimeError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            stack: Vec::new(),
        }
    }

    fn with_frame(mut self, frame: impl Into<String>) -> Self {
        let frame = frame.into();
        if self.stack.last() != Some(&frame) {
            self.stack.push(frame);
        }
        self
    }

    pub fn render(&self) -> String {
        if self.stack.is_empty() {
            return self.message.clone();
        }

        let frames = self
            .stack
            .iter()
            .rev()
            .map(|frame| format!("  at {frame}"))
            .collect::<Vec<_>>()
            .join("\n");
        format!("{}\nstack:\n{}", self.message, frames)
    }
}

impl fmt::Display for RuntimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.render())
    }
}

impl std::error::Error for RuntimeError {}

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Bool(bool),
    Number(i64),
    String(String),
    Object(ObjectValue),
    FunctionRef(String),
    Api(ApiValue),
    LocalModel(LocalModelValue),
    EmbeddingModel(EmbeddingModelValue),
    ImageModel(ImageModelValue),
    Database(DatabaseValue),
    Tool(ToolValue),
    Peer(PeerValue),
    Job(JobValue),
    Result(ResultValue),
    Json(Rc<RefCell<JsonValue>>),
    TokenBuffer(Rc<RefCell<TokenBufferValue>>),
    SourceCursor(Rc<RefCell<SourceCursorValue>>),
    TokenCursor(Rc<RefCell<TokenCursorValue>>),
    Request(RequestValue),
    Response(ResponseValue),
    Unit,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TokenBufferValue {
    pub tokens: Vec<String>,
    pub cursor: usize,
    pub bytes: usize,
}

fn append_token_buffer_token(buffer: &mut TokenBufferValue, token: String) -> Result<(), String> {
    let separator_bytes = usize::from(!buffer.tokens.is_empty());
    let next_bytes = buffer
        .bytes
        .saturating_add(separator_bytes)
        .saturating_add(token.len());
    if next_bytes > MAX_TOKEN_BUFFER_BYTES {
        return Err(format!(
            "token buffer budget exceeded (max {MAX_TOKEN_BUFFER_BYTES} bytes)"
        ));
    }
    buffer.bytes = next_bytes;
    buffer.tokens.push(token);
    Ok(())
}

#[derive(Debug, Clone, PartialEq)]
pub struct SourceCursorValue {
    pub characters: Vec<char>,
    pub cursor: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TokenCursorValue {
    pub tokens: Vec<String>,
    pub cursor: usize,
}

fn string_order(left: &str, right: &str) -> i64 {
    match left.cmp(right) {
        std::cmp::Ordering::Less => -1,
        std::cmp::Ordering::Equal => 0,
        std::cmp::Ordering::Greater => 1,
    }
}

fn unicode_codepoint(text: &str) -> Result<i64, RuntimeError> {
    let mut characters = text.chars();
    match (characters.next(), characters.next()) {
        (Some(character), None) => Ok(i64::from(u32::from(character))),
        _ => Err(RuntimeError::new("String.codepoint requires one Unicode scalar")),
    }
}

fn unicode_from_codepoint(value: i64) -> Result<String, RuntimeError> {
    u32::try_from(value)
        .ok()
        .and_then(char::from_u32)
        .map(|character| character.to_string())
        .ok_or_else(|| RuntimeError::new("String.fromCodepoint requires a Unicode scalar value"))
}

fn token_cursor_call_tokens_at(cursor: &TokenCursorValue, offset: usize) -> String {
    let start = cursor.cursor.saturating_add(offset);
    if cursor.tokens.get(start).map(String::as_str) != Some("lparen") {
        return String::new();
    }
    let mut depth = 0usize;
    let mut captured = Vec::new();
    for token in &cursor.tokens[start..] {
        captured.push(token.clone());
        if token == "lparen" {
            depth += 1;
        }
        if token == "rparen" && depth > 0 {
            depth -= 1;
            if depth == 0 {
                break;
            }
        }
    }
    captured.join("\n")
}

fn token_cursor_call_tokens(cursor: &TokenCursorValue) -> String {
    token_cursor_call_tokens_at(cursor, 0)
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResultValue {
    pub value: Option<Box<Value>>,
    pub error: Option<Box<Value>>,
}

#[derive(Clone)]
pub struct ObjectValue {
    pub class_name: String,
    pub fields: Rc<RefCell<HashMap<String, Value>>>,
}

impl PartialEq for ObjectValue {
    fn eq(&self, other: &Self) -> bool {
        self.class_name == other.class_name && Rc::ptr_eq(&self.fields, &other.fields)
    }
}

impl fmt::Debug for ObjectValue {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("ObjectValue")
            .field("class_name", &self.class_name)
            .finish_non_exhaustive()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ApiValue {
    pub routes: Vec<Route>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    pub method: String,
    pub path: String,
    pub handler: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RequestValue {
    pub method: String,
    pub path: String,
    pub body: String,
    pub headers: HashMap<String, String>,
    pub params: HashMap<String, String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResponseValue {
    pub status: u16,
    pub content_type: String,
    pub body: ResponseBody,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ResponseBody {
    Text(String),
    Binary(Vec<u8>),
    Redirect(String),
    Cookie {
        body: Box<ResponseBody>,
        set_cookie: String,
    },
    OllamaStream(ModelStreamValue),
    JobEventStream(JobEventStreamValue),
}

#[derive(Debug, Clone, PartialEq)]
pub struct ModelStreamValue {
    pub model: LocalModelValue,
    pub prompt: String,
    pub image: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct JobEventStreamValue {
    pub id: u64,
    pub timeout_ms: usize,
    pub heartbeat_ms: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LocalModelValue {
    pub provider: LocalModelProvider,
    pub model: String,
    pub endpoint: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum LocalModelProvider {
    Ollama,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EmbeddingModelValue {
    pub provider: EmbeddingModelProvider,
    pub model: String,
    pub endpoint: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum EmbeddingModelProvider {
    Ollama,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ImageModelValue {
    pub provider: ImageModelProvider,
    pub model: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ImageModelProvider {
    Native,
    Onnx,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DatabaseValue {
    pub provider: DatabaseProvider,
    pub locator: String,
    pub closed: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum DatabaseProvider {
    Sqlite,
    Postgres,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ToolValue {
    pub name: String,
    pub handler: ToolHandler,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ToolHandler {
    Local(String),
    Remote { address: String, path: String },
}

#[derive(Debug, Clone, PartialEq)]
pub struct PeerValue {
    pub name: String,
    pub address: String,
    pub created_at: i64,
    pub updated_at: i64,
    pub healthy: bool,
    pub last_status: i64,
    pub last_error: String,
    pub last_health_at: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct JobValue {
    pub id: u64,
    pub name: String,
    pub status: JobStatus,
    pub progress: i64,
    pub stage: String,
    pub result: Option<String>,
    pub on_complete: Option<String>,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum JobStatus {
    Pending,
    Running,
    Complete,
    Failed,
    Canceled,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RuntimeOptions {
    pub harness_name: Option<String>,
    pub settings: HashMap<String, String>,
    pub compiler_invocation: bool,
}

impl Default for RuntimeOptions {
    fn default() -> Self {
        let mut settings = HashMap::new();
        settings.insert("vision_model".to_string(), "ollama://llava:13b".to_string());
        settings.insert("active_model".to_string(), "vision".to_string());
        settings.insert("model.vision".to_string(), "ollama://llava:13b".to_string());
        settings.insert(
            "model.fast".to_string(),
            "ollama://llama3.2:latest".to_string(),
        );
        settings.insert(
            "image_model".to_string(),
            "diffusion://onnx/models/sdxl".to_string(),
        );
        settings.insert(
            "model.image".to_string(),
            "diffusion://onnx/models/sdxl".to_string(),
        );
        settings.insert(
            "model.embed".to_string(),
            "embedding://ollama/nomic-embed-text".to_string(),
        );
        settings.insert(
            "compiler.input".to_string(),
            "examples/hello.oox".to_string(),
        );
        settings.insert("compiler.mode".to_string(), "compile".to_string());
        settings.insert(
            "compiler.symbols".to_string(),
            "build/symbols/objective-oxide-0.1.0.symbols.json".to_string(),
        );
        Self {
            harness_name: None,
            settings,
            compiler_invocation: false,
        }
    }
}

impl RuntimeOptions {
    /// Compiler execution has independent resource requirements from the target
    /// program it emits. Target runtime budgets are applied when that program runs.
    pub fn for_compiler_invocation(mut self) -> Self {
        self.settings.remove("runtime.max_call_depth");
        self.settings.remove("runtime.max_instruction_steps");
        self.settings.remove("runtime.max_execution_ms");
        self.compiler_invocation = true;
        self
    }
}

pub struct Runtime<'a> {
    functions: HashMap<&'a str, &'a Function>,
    classes: HashMap<&'a str, &'a Class>,
    output: Vec<String>,
    output_bytes: usize,
    options: RuntimeOptions,
    call_depth: usize,
    max_call_depth: usize,
    call_stack: Vec<String>,
    execution_steps: usize,
    max_execution_steps: usize,
    execution_started_at: Instant,
    max_execution_duration: Duration,
    next_job_id: u64,
    resolved_models: HashSet<String>,
    tools: HashMap<String, ToolHandler>,
    services: HashMap<String, PeerValue>,
    jobs: HashMap<u64, JobValue>,
    rate_limit_buckets: HashMap<String, RateLimitBucket>,
    route_cursors: HashMap<String, usize>,
    server_metrics: ServerMetrics,
}

#[derive(Debug, Clone, PartialEq)]
struct RateLimitBucket {
    window_started_at: u64,
    requests: usize,
}

#[derive(Debug, Clone)]
struct ServerMetrics {
    started_at: Instant,
    requests_total: u64,
    responses_2xx: u64,
    responses_3xx: u64,
    responses_4xx: u64,
    responses_5xx: u64,
    response_bytes_total: u64,
}

impl ServerMetrics {
    fn new() -> Self {
        Self {
            started_at: Instant::now(),
            requests_total: 0,
            responses_2xx: 0,
            responses_3xx: 0,
            responses_4xx: 0,
            responses_5xx: 0,
            response_bytes_total: 0,
        }
    }
}

impl<'a> Runtime<'a> {
    pub fn new(program: &'a Program) -> Self {
        Self::with_options(program, RuntimeOptions::default())
    }

    pub fn with_options(program: &'a Program, options: RuntimeOptions) -> Self {
        let mut functions = HashMap::new();
        let mut classes = HashMap::new();

        for item in &program.items {
            match item {
                Item::Import(_) => {}
                Item::Function(function) => {
                    functions.insert(function.name.as_str(), function);
                }
                Item::Class(class) => {
                    classes.insert(class.name.as_str(), class);
                }
                Item::Protocol(_) => {}
            }
        }

        let max_call_depth = setting_usize(
            &options.settings,
            "runtime.max_call_depth",
            MAX_SOURCE_CALL_DEPTH,
        );
        let max_execution_steps = setting_usize(
            &options.settings,
            "runtime.max_instruction_steps",
            MAX_SOURCE_STEPS,
        );
        let max_execution_duration = Duration::from_millis(if options.compiler_invocation {
            MAX_COMPILER_EXECUTION_MS
        } else {
            setting_usize(
                &options.settings,
                "runtime.max_execution_ms",
                MAX_RUNTIME_EXECUTION_MS,
            )
        } as u64);

        Self {
            functions,
            classes,
            output: Vec::new(),
            output_bytes: 0,
            options,
            call_depth: 0,
            max_call_depth,
            call_stack: Vec::new(),
            execution_steps: 0,
            max_execution_steps,
            execution_started_at: Instant::now(),
            max_execution_duration,
            next_job_id: next_persisted_job_id(),
            resolved_models: HashSet::new(),
            tools: HashMap::new(),
            services: load_peer_registry().unwrap_or_default(),
            jobs: HashMap::new(),
            rate_limit_buckets: HashMap::new(),
            route_cursors: HashMap::new(),
            server_metrics: ServerMetrics::new(),
        }
    }

    pub fn run_main(&mut self) -> Result<Value, RuntimeError> {
        self.call_function("main", Vec::new())
    }

    pub fn take_output(self) -> Vec<String> {
        self.output
    }

    fn capture_output(&mut self, text: String) -> Result<(), RuntimeError> {
        let max_output_bytes = setting_usize(
            &self.options.settings,
            "runtime.max_output_bytes",
            MAX_RUNTIME_OUTPUT_BYTES,
        );
        let next_output_bytes = self.output_bytes.saturating_add(text.len());
        if next_output_bytes > max_output_bytes {
            return Err(RuntimeError::new(format!(
                "runtime output budget exceeded (max {max_output_bytes} bytes)"
            )));
        }
        self.output_bytes = next_output_bytes;
        self.output.push(text);
        Ok(())
    }

    pub fn options(&self) -> &RuntimeOptions {
        &self.options
    }

    pub fn hydrate_startup_models(&mut self) -> Result<Vec<String>, RuntimeError> {
        let Some(setting) = self.options.settings.get("model.fetch_on_startup") else {
            return Ok(Vec::new());
        };
        let names = startup_model_names(setting, &self.options.settings);
        let dependencies = names
            .iter()
            .map(|name| {
                self.model_dependency(name).and_then(|dependency| {
                    self.model_expected_digest(name)
                        .map(|digest| (name.clone(), dependency, digest))
                })
            })
            .collect::<Result<Vec<_>, _>>()?;

        let mut hydrated = Vec::new();
        for (name, dependency, digest) in dependencies {
            if dependency.starts_with("ollama://") {
                self.require_model(&dependency, digest.as_deref())?;
            } else if dependency.starts_with("embedding://") {
                self.require_embedding_model(&dependency, digest.as_deref())?;
            } else if dependency.starts_with("diffusion://") {
                self.require_image_model(&dependency)?;
            } else {
                return Err(RuntimeError::new(format!(
                    "unsupported startup model dependency `{dependency}`"
                )));
            }
            hydrated.push(name);
        }

        Ok(hydrated)
    }

    fn max_request_bytes(&self) -> usize {
        setting_usize(
            &self.options.settings,
            "server.max_request_bytes",
            MAX_REQUEST_BYTES,
        )
    }

    fn max_media_bytes(&self) -> usize {
        setting_usize(&self.options.settings, "media.max_bytes", MAX_MEDIA_BYTES)
    }

    fn require_allowed_outbound_address(&self, address: &str) -> Result<(), RuntimeError> {
        if !is_valid_outbound_address(address) {
            return Err(RuntimeError::new(
                "outbound address must be an exact host:port without a scheme, path, or credentials",
            ));
        }

        let allowed = self
            .options
            .settings
            .get("network.allowed_hosts")
            .map(String::as_str)
            .unwrap_or_default()
            .split(',')
            .filter(|entry| !entry.is_empty())
            .collect::<Vec<_>>();
        if allowed.iter().any(|entry| *entry == address) {
            Ok(())
        } else {
            Err(RuntimeError::new(format!(
                "outbound address `{address}` is not listed in network.allowed_hosts"
            )))
        }
    }

    fn server_read_timeout_ms(&self) -> usize {
        setting_usize(
            &self.options.settings,
            "server.read_timeout_ms",
            SERVER_READ_TIMEOUT_MS,
        )
    }

    fn server_write_timeout_ms(&self) -> usize {
        setting_usize(
            &self.options.settings,
            "server.write_timeout_ms",
            SERVER_WRITE_TIMEOUT_MS,
        )
    }

    fn server_rate_limit_requests(&self) -> usize {
        setting_usize(
            &self.options.settings,
            "server.rate_limit_requests",
            SERVER_RATE_LIMIT_REQUESTS,
        )
    }

    fn server_rate_limit_window_ms(&self) -> usize {
        setting_usize(
            &self.options.settings,
            "server.rate_limit_window_ms",
            SERVER_RATE_LIMIT_WINDOW_MS,
        )
    }

    fn server_rate_limit_buckets(&self) -> usize {
        setting_usize(
            &self.options.settings,
            "server.rate_limit_buckets",
            SERVER_RATE_LIMIT_BUCKETS,
        )
    }

    fn server_peer_health_ttl_ms(&self) -> usize {
        setting_usize(
            &self.options.settings,
            "server.peer_health_ttl_ms",
            SERVER_PEER_HEALTH_TTL_MS,
        )
    }

    fn server_admin_token(&self) -> Option<&str> {
        self.options
            .settings
            .get("server.admin_token")
            .map(String::as_str)
            .filter(|token| !token.is_empty())
    }

    fn allows_diagnostics(&self, headers: &HashMap<String, String>) -> bool {
        let Some(expected) = self.server_admin_token() else {
            return false;
        };
        let Some(actual) = headers.get("x-oox-admin-token") else {
            return false;
        };
        fixed_time_equal(expected, actual)
    }

    fn allow_request_from(&mut self, client: &str, now: u64) -> bool {
        let window_ms = self.server_rate_limit_window_ms() as u64;
        let limit = self.server_rate_limit_requests();
        self.rate_limit_buckets
            .retain(|_, bucket| now.saturating_sub(bucket.window_started_at) < window_ms);

        if let Some(bucket) = self.rate_limit_buckets.get_mut(client) {
            if bucket.requests >= limit {
                return false;
            }
            bucket.requests += 1;
            return true;
        }

        if self.rate_limit_buckets.len() >= self.server_rate_limit_buckets() {
            return false;
        }
        self.rate_limit_buckets.insert(
            client.to_string(),
            RateLimitBucket {
                window_started_at: now,
                requests: 1,
            },
        );
        true
    }

    fn max_active_jobs(&self) -> usize {
        setting_usize(&self.options.settings, "jobs.max_active", MAX_ACTIVE_JOBS)
    }

    fn job_stream_timeout_ms(&self) -> usize {
        setting_usize(
            &self.options.settings,
            "jobs.stream_timeout_ms",
            JOB_STREAM_TIMEOUT_MS,
        )
    }

    fn job_stream_heartbeat_ms(&self) -> usize {
        setting_usize(
            &self.options.settings,
            "jobs.stream_heartbeat_ms",
            JOB_STREAM_HEARTBEAT_MS,
        )
    }

    fn image_job_timeout_ms(&self) -> usize {
        setting_usize(
            &self.options.settings,
            "jobs.image_timeout_ms",
            IMAGE_JOB_TIMEOUT_MS,
        )
    }

    fn model_retry_attempts(&self) -> usize {
        model_retry_attempts(&self.options.settings)
    }

    fn job_retention_ms(&self) -> usize {
        setting_usize(
            &self.options.settings,
            "jobs.retention_ms",
            JOB_RETENTION_MS,
        )
    }

    fn job_progress_retention_ms(&self) -> usize {
        setting_usize(
            &self.options.settings,
            "jobs.progress_retention_ms",
            JOB_PROGRESS_RETENTION_MS,
        )
    }

    fn job_list_limit(&self) -> usize {
        setting_usize(&self.options.settings, "jobs.list_limit", JOB_LIST_LIMIT)
    }

    fn job_list_max_limit(&self) -> usize {
        setting_usize(
            &self.options.settings,
            "jobs.list_max_limit",
            JOB_LIST_MAX_LIMIT,
        )
    }

    fn model_endpoint(&self) -> String {
        self.options
            .settings
            .get("model.endpoint")
            .cloned()
            .unwrap_or_else(|| "127.0.0.1:11434".to_string())
    }

    fn job_by_id(&mut self, id: u64) -> Result<JobValue, RuntimeError> {
        if let Some(job) = load_job(id)? {
            self.jobs.insert(id, job.clone());
            return Ok(job);
        }

        self.jobs
            .get(&id)
            .cloned()
            .ok_or_else(|| RuntimeError::new(format!("unknown job `{id}`")))
    }

    fn persist_job(&mut self, job: &JobValue) -> Result<(), RuntimeError> {
        self.jobs.insert(job.id, job.clone());
        save_job(job)
    }

    pub fn recover_interrupted_jobs(&mut self) -> Result<usize, RuntimeError> {
        let mut recovered = 0;
        for mut job in load_all_jobs()? {
            if job.status == JobStatus::Running {
                job.status = JobStatus::Failed;
                job.progress = 100;
                job.stage = "interrupted".to_string();
                job.result = Some("worker interrupted before completion".to_string());
                job.updated_at = now_epoch_ms();
                save_job(&job)?;
                recovered += 1;
            }
            self.jobs.insert(job.id, job);
        }
        self.next_job_id = next_persisted_job_id();
        Ok(recovered)
    }

    pub fn cleanup_job_registry(&mut self) -> Result<usize, RuntimeError> {
        let removed = cleanup_terminal_jobs(self.job_retention_ms())?
            + cleanup_progress_files(self.job_progress_retention_ms())?;
        self.jobs.retain(|_, job| job_store_path(job.id).exists());
        self.next_job_id = next_persisted_job_id();
        Ok(removed)
    }

    fn enqueue_image_job(
        &mut self,
        model: ImageModelValue,
        prompt: String,
    ) -> Result<JobValue, RuntimeError> {
        let job = self.admit_worker_job("image-generation")?;

        let worker_job = job.clone();
        let timeout_ms = self.image_job_timeout_ms();
        thread::spawn(move || {
            let Ok(Some(mut running)) = claim_worker_job(worker_job, 25, "generating") else {
                return;
            };

            let result = generate_image_for_job(&model, &prompt, &mut running, timeout_ms);
            finish_worker_job(running, result);
        });

        Ok(job)
    }

    fn enqueue_text_job(
        &mut self,
        model: LocalModelValue,
        prompt: String,
        image: Option<String>,
    ) -> Result<JobValue, RuntimeError> {
        let job = self.admit_worker_job("text-completion")?;

        let worker_job = job.clone();
        let retry_attempts = self.model_retry_attempts();
        thread::spawn(move || {
            let Ok(Some(running)) = claim_worker_job(worker_job, 50, "completing") else {
                return;
            };

            let result =
                complete_with_model_value(&model, &prompt, image.as_deref(), retry_attempts)
                    .map(|answer| text_job_result(&model, &answer));
            finish_worker_job(running, result);
        });

        Ok(job)
    }

    fn enqueue_embedding_job(
        &mut self,
        model: EmbeddingModelValue,
        text: String,
    ) -> Result<JobValue, RuntimeError> {
        let job = self.admit_worker_job("embedding")?;

        let worker_job = job.clone();
        let retry_attempts = self.model_retry_attempts();
        thread::spawn(move || {
            let Ok(Some(running)) = claim_worker_job(worker_job, 50, "embedding") else {
                return;
            };

            let result = embed_with_model_value(&model, &text, retry_attempts)
                .map(|embedding| embedding_job_result(&model, &embedding));
            finish_worker_job(running, result);
        });

        Ok(job)
    }

    fn admit_worker_job(&mut self, name: &str) -> Result<JobValue, RuntimeError> {
        let _process_guard = job_admission_lock();
        let _file_guard = acquire_job_admission_file_lock()?;
        let active_jobs = active_job_count(&self.jobs)?;
        let max_active_jobs = self.max_active_jobs();
        if active_jobs >= max_active_jobs {
            return Err(RuntimeError::new(format!(
                "job queue is full: {active_jobs} active jobs, limit {max_active_jobs}"
            )));
        }
        let id = self.next_job_id.max(next_persisted_job_id());
        self.next_job_id = id + 1;
        let now = now_epoch_ms();
        let job = JobValue {
            id,
            name: name.to_string(),
            status: JobStatus::Pending,
            progress: 0,
            stage: "queued".to_string(),
            result: None,
            on_complete: None,
            created_at: now,
            updated_at: now,
        };
        self.persist_job(&job)?;
        Ok(job)
    }

    fn await_job(&mut self, id: u64) -> Result<JobValue, RuntimeError> {
        let started = Instant::now();
        loop {
            let job = self.job_by_id(id)?;
            if job_is_terminal(&job.status) {
                return Ok(job);
            }
            if started.elapsed() >= Duration::from_secs(30) {
                return Ok(job);
            }
            thread::sleep(Duration::from_millis(25));
            if let Some(job) = load_job(id)? {
                self.jobs.insert(id, job);
            }
        }
    }

    fn call_function(&mut self, name: &str, args: Vec<Value>) -> Result<Value, RuntimeError> {
        if self.call_depth == 0 {
            self.execution_steps = 0;
            self.execution_started_at = Instant::now();
        }
        if name == "println" {
            return self.builtin_println(args);
        }

        let function = self
            .functions
            .get(name)
            .ok_or_else(|| RuntimeError::new(format!("unknown function `{name}`")))?;

        if function.params.len() != args.len() {
            return Err(RuntimeError::new(format!(
                "`{name}` expected {} arguments, got {}",
                function.params.len(),
                args.len()
            )));
        }

        if self.call_depth >= self.max_call_depth {
            let mut trace = self
                .call_stack
                .iter()
                .rev()
                .take(8)
                .cloned()
                .collect::<Vec<_>>();
            trace.reverse();
            return Err(RuntimeError::new(format!(
                "runtime call depth exceeded (max {}); recent calls: {}",
                self.max_call_depth,
                trace.join(" -> ")
            )));
        }

        let mut scope = Scope::default();
        for (param, value) in function.params.iter().zip(args) {
            scope.bindings.insert(param.name.clone(), value);
        }

        self.call_depth += 1;
        self.call_stack.push(name.to_string());
        let result = match self.eval_block(&function.body, &mut scope) {
            Ok(ControlFlow::Continue) => Ok(Value::Unit),
            Ok(ControlFlow::Return(value)) => Ok(value),
            Err(error) => Err(error.with_frame(format!("{name}()"))),
        };
        self.call_stack.pop();
        self.call_depth -= 1;
        result
    }

    fn builtin_println(&mut self, args: Vec<Value>) -> Result<Value, RuntimeError> {
        let text = args.iter().map(format_value).collect::<Vec<_>>().join(" ");
        self.capture_output(text.clone())?;
        println!("{text}");
        Ok(Value::Unit)
    }

    fn charge_source_step(&mut self, context: &str) -> Result<(), RuntimeError> {
        if self.execution_started_at.elapsed() >= self.max_execution_duration {
            return Err(RuntimeError::new(format!(
                "runtime execution deadline exceeded (max {} ms) during {context}; calls: {}",
                self.max_execution_duration.as_millis(),
                self.call_stack.join(" -> ")
            )));
        }
        if self.execution_steps >= self.max_execution_steps {
            return Err(RuntimeError::new(format!(
                "runtime instruction budget exceeded (max {}) during {context}; calls: {}",
                self.max_execution_steps,
                self.call_stack.join(" -> ")
            )));
        }
        self.execution_steps += 1;
        Ok(())
    }

    fn eval_block(
        &mut self,
        block: &Block,
        scope: &mut Scope,
    ) -> Result<ControlFlow, RuntimeError> {
        for statement in &block.statements {
            match self.eval_stmt(statement, scope)? {
                ControlFlow::Continue => {}
                control @ ControlFlow::Return(_) => return Ok(control),
            }
        }
        Ok(ControlFlow::Continue)
    }

    fn eval_stmt(
        &mut self,
        statement: &Stmt,
        scope: &mut Scope,
    ) -> Result<ControlFlow, RuntimeError> {
        self.charge_source_step("statement")?;
        match statement {
            Stmt::Let { name, value } => {
                let value = self.eval_expr(value, scope)?;
                scope.bindings.insert(name.clone(), value);
                Ok(ControlFlow::Continue)
            }
            Stmt::TryLet { name, value } => match self.eval_expr(value, scope)? {
                Value::Result(result) => match (result.value, result.error) {
                    (Some(value), None) => {
                        scope.bindings.insert(name.clone(), *value);
                        Ok(ControlFlow::Continue)
                    }
                    (None, Some(error)) => Ok(ControlFlow::Return(Value::Result(ResultValue {
                        value: None,
                        error: Some(error),
                    }))),
                    _ => Err(RuntimeError::new("invalid Result runtime value")),
                },
                other => Err(RuntimeError::new(format!(
                    "try expects Result, got {}",
                    type_name(&other)
                ))),
            },
            Stmt::Assign { target, value } => {
                let value = self.eval_expr(value, scope)?;
                self.assign(target, value, scope)?;
                Ok(ControlFlow::Continue)
            }
            Stmt::Return(value) => {
                let value = match value {
                    Some(value) => self.eval_expr(value, scope)?,
                    None => Value::Unit,
                };
                Ok(ControlFlow::Return(value))
            }
            Stmt::Expr(expr) => {
                self.eval_expr(expr, scope)?;
                Ok(ControlFlow::Continue)
            }
            Stmt::If {
                condition,
                then_block,
                else_block,
            } => {
                let condition = self.eval_expr(condition, scope)?;
                match condition {
                    Value::Bool(true) => self.eval_block(then_block, scope),
                    Value::Bool(false) => match else_block {
                        Some(else_block) => self.eval_block(else_block, scope),
                        None => Ok(ControlFlow::Continue),
                    },
                    other => Err(RuntimeError::new(format!(
                        "if condition must be Bool, got {}",
                        type_name(&other)
                    ))),
                }
            }
            Stmt::While { condition, body } => {
                const MAX_RUNTIME_LOOP_ITERATIONS: usize = 1_000_000;
                for _ in 0..MAX_RUNTIME_LOOP_ITERATIONS {
                    match self.eval_expr(condition, scope)? {
                        Value::Bool(true) => match self.eval_block(body, scope)? {
                            ControlFlow::Continue => {}
                            flow @ ControlFlow::Return(_) => return Ok(flow),
                        },
                        Value::Bool(false) => return Ok(ControlFlow::Continue),
                        other => {
                            return Err(RuntimeError::new(format!(
                                "while condition must be Bool, got {}",
                                type_name(&other)
                            )));
                        }
                    }
                }
                Err(RuntimeError::new("while loop exceeded iteration limit"))
            }
        }
    }

    fn eval_expr(&mut self, expr: &Expr, scope: &mut Scope) -> Result<Value, RuntimeError> {
        self.charge_source_step("expression")?;
        match expr {
            Expr::Ident(name) => {
                if let Some(value) = scope.bindings.get(name) {
                    return Ok(value.clone());
                }
                if self.functions.contains_key(name.as_str()) {
                    return Ok(Value::FunctionRef(name.clone()));
                }
                if self.classes.contains_key(name.as_str()) {
                    return self.construct_object(name, vec![]);
                }
                Err(RuntimeError::new(format!("unknown binding `{name}`")))
            }
            Expr::Member { base, field } => match self.eval_expr(base, scope)? {
                Value::Object(object) => object.fields.borrow().get(field).cloned().ok_or_else(|| {
                    RuntimeError::new(format!(
                        "unknown field `{}` on `{}`",
                        field, object.class_name
                    ))
                }),
                other => Err(RuntimeError::new(format!(
                    "cannot read field `{field}` from {}",
                    type_name(&other)
                ))),
            },
            Expr::String(value) => Ok(Value::String(value.clone())),
            Expr::Bool(value) => Ok(Value::Bool(*value)),
            Expr::Number(value) => Ok(Value::Number(*value)),
            Expr::Call { callee, args } => {
                let args = args
                    .iter()
                    .map(|arg| self.eval_expr(arg, scope))
                    .collect::<Result<Vec<_>, _>>()?;
                self.eval_call(callee, args)
            }
            Expr::KeywordConstruct { callee, selector } => {
                let args = self.eval_selector_args(selector, scope)?;
                self.construct_object(callee, args)
            }
            Expr::MessageSend { receiver, selector } => {
                let receiver_name = match receiver.as_ref() {
                    Expr::Ident(name) => Some(name.as_str()),
                    _ => None,
                };
                let receiver = self.eval_expr(receiver, scope)?;
                self.send_message(receiver, receiver_name, selector, scope)
            }
        }
    }

    fn eval_call(&mut self, callee: &Expr, args: Vec<Value>) -> Result<Value, RuntimeError> {
        match callee {
            Expr::Ident(name) => self.call_function(name, args),
            Expr::Member { base, field } => match base.as_ref() {
                Expr::Ident(base) if base == "Api" && field == "new" => {
                    expect_arity("Api.new", 0, args.len())?;
                    Ok(Value::Api(ApiValue { routes: Vec::new() }))
                }
                Expr::Ident(base) if base == "Session" && field == "issue" => {
                    expect_arity("Session.issue", 1, args.len())?;
                    let subject = expect_string(args.into_iter().next().unwrap(), "Session.issue")?;
                    Ok(Value::String(issue_session_token(
                        &self.session_secret()?,
                        &subject,
                        self.session_ttl_ms(),
                    )?))
                }
                Expr::Ident(base) if base == "Session" && field == "subject" => {
                    expect_arity("Session.subject", 1, args.len())?;
                    let token = expect_string(args.into_iter().next().unwrap(), "Session.subject")?;
                    Ok(Value::String(session_subject(
                        &self.session_secret()?,
                        &token,
                    )?))
                }
                Expr::Ident(base) if base == "Session" && field == "issueRole" => {
                    expect_arity("Session.issueRole", 2, args.len())?;
                    let mut args = args.into_iter();
                    let subject = expect_string(args.next().unwrap(), "Session.issueRole subject")?;
                    let role = expect_string(args.next().unwrap(), "Session.issueRole role")?;
                    Ok(Value::String(issue_session_token_with_role(
                        &self.session_secret()?,
                        &subject,
                        &role,
                        self.session_ttl_ms(),
                    )?))
                }
                Expr::Ident(base) if base == "Session" && field == "role" => {
                    expect_arity("Session.role", 1, args.len())?;
                    let token = expect_string(args.into_iter().next().unwrap(), "Session.role")?;
                    Ok(Value::String(session_role(
                        &self.session_secret()?,
                        &token,
                    )?))
                }
                Expr::Ident(base) if base == "Session" && field == "hasRole" => {
                    expect_arity("Session.hasRole", 2, args.len())?;
                    let mut args = args.into_iter();
                    let token = expect_string(args.next().unwrap(), "Session.hasRole token")?;
                    let role = expect_string(args.next().unwrap(), "Session.hasRole role")?;
                    Ok(Value::Bool(session_has_role(
                        &self.session_secret()?,
                        &token,
                        &role,
                    )))
                }
                Expr::Ident(base) if base == "Session" && field == "csrf" => {
                    expect_arity("Session.csrf", 1, args.len())?;
                    let session = expect_string(args.into_iter().next().unwrap(), "Session.csrf")?;
                    Ok(Value::String(issue_csrf_token(
                        &self.session_secret()?,
                        &session,
                        self.csrf_ttl_ms(),
                    )?))
                }
                Expr::Ident(base) if base == "Session" && field == "validateCsrf" => {
                    expect_arity("Session.validateCsrf", 2, args.len())?;
                    let mut args = args.into_iter();
                    let session =
                        expect_string(args.next().unwrap(), "Session.validateCsrf session")?;
                    let token = expect_string(args.next().unwrap(), "Session.validateCsrf token")?;
                    Ok(Value::Bool(validate_csrf_token(
                        &self.session_secret()?,
                        &session,
                        &token,
                    )))
                }
                Expr::Ident(base) if base == "Audit" && field == "record" => {
                    expect_arity("Audit.record", 3, args.len())?;
                    let mut args = args.into_iter();
                    let actor = expect_string(args.next().unwrap(), "Audit.record actor")?;
                    let action = expect_string(args.next().unwrap(), "Audit.record action")?;
                    let target = expect_string(args.next().unwrap(), "Audit.record target")?;
                    record_audit_event(&actor, &action, &target)?;
                    Ok(Value::Unit)
                }
                Expr::Ident(base) if base == "Payment" && field == "verifyWebhook" => {
                    expect_arity("Payment.verifyWebhook", 2, args.len())?;
                    let mut args = args.into_iter();
                    let payload =
                        expect_string(args.next().unwrap(), "Payment.verifyWebhook payload")?;
                    let signature =
                        expect_string(args.next().unwrap(), "Payment.verifyWebhook signature")?;
                    Ok(Value::Bool(verify_webhook_signature(
                        &self.payment_webhook_secret()?,
                        &payload,
                        &signature,
                    )))
                }
                Expr::Ident(base) if base == "Payment" && field == "verifyWebhookAt" => {
                    expect_arity("Payment.verifyWebhookAt", 3, args.len())?;
                    let mut args = args.into_iter();
                    let payload =
                        expect_string(args.next().unwrap(), "Payment.verifyWebhookAt payload")?;
                    let signature =
                        expect_string(args.next().unwrap(), "Payment.verifyWebhookAt signature")?;
                    let timestamp =
                        expect_number(args.next().unwrap(), "Payment.verifyWebhookAt timestamp")?;
                    Ok(Value::Bool(verify_webhook_signature_at(
                        &self.payment_webhook_secret()?,
                        &payload,
                        &signature,
                        timestamp,
                        unix_time_ms(),
                        self.payment_webhook_tolerance_ms(),
                    )))
                }
                Expr::Ident(base) if base == "Payment" && field == "checkoutRedirect" => {
                    expect_arity("Payment.checkoutRedirect", 1, args.len())?;
                    let target = expect_string(
                        args.into_iter().next().unwrap(),
                        "Payment.checkoutRedirect",
                    )?;
                    validate_payment_checkout_target(&target, &self.payment_checkout_origin()?)?;
                    Ok(Value::Response(ResponseValue {
                        status: 303,
                        content_type: "text/plain; charset=utf-8".to_string(),
                        body: ResponseBody::Redirect(target),
                    }))
                }
                Expr::Ident(base) if base == "Payment" && field == "createCheckout" => {
                    expect_arity("Payment.createCheckout", 4, args.len())?;
                    let mut args = args.into_iter();
                    let order_id =
                        expect_string(args.next().unwrap(), "Payment.createCheckout order")?;
                    let amount =
                        expect_number(args.next().unwrap(), "Payment.createCheckout amount")?;
                    let success_path =
                        expect_string(args.next().unwrap(), "Payment.createCheckout success path")?;
                    let cancel_path =
                        expect_string(args.next().unwrap(), "Payment.createCheckout cancel path")?;
                    let target = self.create_checkout_session(
                        &order_id,
                        amount,
                        &success_path,
                        &cancel_path,
                    )?;
                    Ok(Value::Response(ResponseValue {
                        status: 303,
                        content_type: "text/plain; charset=utf-8".to_string(),
                        body: ResponseBody::Redirect(target),
                    }))
                }
                Expr::Ident(base) if base == "Clock" && field == "now" => {
                    expect_arity("Clock.now", 0, args.len())?;
                    Ok(Value::Number(now_epoch_ms()))
                }
                Expr::Ident(base) if base == "Id" && field == "new" => {
                    expect_arity("Id.new", 0, args.len())?;
                    Ok(Value::String(new_identifier()))
                }
                Expr::Ident(base) if base == "Result" && field == "ok" => {
                    expect_arity("Result.ok", 1, args.len())?;
                    Ok(Value::Result(ResultValue {
                        value: Some(Box::new(args.into_iter().next().unwrap())),
                        error: None,
                    }))
                }
                Expr::Ident(base) if base == "Result" && field == "err" => {
                    expect_arity("Result.err", 1, args.len())?;
                    Ok(Value::Result(ResultValue {
                        value: None,
                        error: Some(Box::new(args.into_iter().next().unwrap())),
                    }))
                }
                Expr::Ident(base) if base == "Number" && field == "parse" => {
                    expect_arity("Number.parse", 1, args.len())?;
                    let source = expect_string(args.into_iter().next().unwrap(), "Number.parse")?;
                    let value = source.parse::<i64>().map_err(|_| {
                        RuntimeError::new("Number.parse requires an integer string")
                    })?;
                    Ok(Value::Number(value))
                }
                Expr::Ident(base) if base == "Number" && field == "parseOr" => {
                    expect_arity("Number.parseOr", 2, args.len())?;
                    let mut args = args.into_iter();
                    let source = expect_string(args.next().unwrap(), "Number.parseOr source")?;
                    let fallback = expect_number(args.next().unwrap(), "Number.parseOr fallback")?;
                    Ok(Value::Number(source.parse::<i64>().unwrap_or(fallback)))
                }
                Expr::Ident(base) if base == "Number" && field == "toString" => {
                    expect_arity("Number.toString", 1, args.len())?;
                    let value = expect_number(args.into_iter().next().unwrap(), "Number.toString")?;
                    Ok(Value::String(value.to_string()))
                }
                Expr::Ident(base) if base == "Number" && field == "isPositive" => {
                    expect_arity("Number.isPositive", 1, args.len())?;
                    let value =
                        expect_number(args.into_iter().next().unwrap(), "Number.isPositive")?;
                    Ok(Value::Bool(value > 0))
                }
                Expr::Ident(base) if base == "Number" && field == "add" => {
                    expect_arity("Number.add", 2, args.len())?;
                    let mut args = args.into_iter();
                    let left = expect_number(args.next().unwrap(), "Number.add left")?;
                    let right = expect_number(args.next().unwrap(), "Number.add right")?;
                    Ok(Value::Number(left.saturating_add(right)))
                }
                Expr::Ident(base) if base == "Number" && field == "subtract" => {
                    expect_arity("Number.subtract", 2, args.len())?;
                    let mut args = args.into_iter();
                    let left = expect_number(args.next().unwrap(), "Number.subtract left")?;
                    let right = expect_number(args.next().unwrap(), "Number.subtract right")?;
                    Ok(Value::Number(left.saturating_sub(right)))
                }
                Expr::Ident(base) if base == "String" && field == "concat" => {
                    expect_arity("String.concat", 2, args.len())?;
                    let mut args = args.into_iter();
                    let left = expect_string(args.next().unwrap(), "String.concat left")?;
                    let right = expect_string(args.next().unwrap(), "String.concat right")?;
                    Ok(Value::String(bounded_string_concat(&left, &right)?))
                }
                Expr::Ident(base) if base == "String" && field == "firstLine" => {
                    expect_arity("String.firstLine", 1, args.len())?;
                    let source =
                        expect_string(args.into_iter().next().unwrap(), "String.firstLine")?;
                    Ok(Value::String(
                        source.lines().next().unwrap_or_default().to_string(),
                    ))
                }
                Expr::Ident(base) if base == "String" && field == "afterFirstLine" => {
                    expect_arity("String.afterFirstLine", 1, args.len())?;
                    let source =
                        expect_string(args.into_iter().next().unwrap(), "String.afterFirstLine")?;
                    Ok(Value::String(
                        source
                            .split_once('\n')
                            .map(|(_, rest)| rest)
                            .unwrap_or_default()
                            .to_string(),
                    ))
                }
                Expr::Ident(base) if base == "String" && field == "startsWith" => {
                    expect_arity("String.startsWith", 2, args.len())?;
                    let mut args = args.into_iter();
                    let source = expect_string(args.next().unwrap(), "String.startsWith source")?;
                    let prefix = expect_string(args.next().unwrap(), "String.startsWith prefix")?;
                    Ok(Value::Bool(source.starts_with(&prefix)))
                }
                Expr::Ident(base) if base == "String" && field == "equals" => {
                    expect_arity("String.equals", 2, args.len())?;
                    let mut args = args.into_iter();
                    let left = expect_string(args.next().unwrap(), "String.equals left")?;
                    let right = expect_string(args.next().unwrap(), "String.equals right")?;
                    Ok(Value::Bool(left == right))
                }
                Expr::Ident(base) if base == "String" && field == "compare" => {
                    expect_arity("String.compare", 2, args.len())?;
                    let mut args = args.into_iter();
                    let left = expect_string(args.next().unwrap(), "String.compare left")?;
                    let right = expect_string(args.next().unwrap(), "String.compare right")?;
                    Ok(Value::Number(string_order(&left, &right)))
                }
                Expr::Ident(base) if base == "String" && field == "codepoint" => {
                    expect_arity("String.codepoint", 1, args.len())?;
                    let text = expect_string(args.into_iter().next().unwrap(), "String.codepoint")?;
                    unicode_codepoint(&text).map(Value::Number)
                }
                Expr::Ident(base) if base == "String" && field == "fromCodepoint" => {
                    expect_arity("String.fromCodepoint", 1, args.len())?;
                    let value = expect_number(args.into_iter().next().unwrap(), "String.fromCodepoint")?;
                    unicode_from_codepoint(value).map(Value::String)
                }
                Expr::Ident(base) if base == "String" && field == "isEmpty" => {
                    expect_arity("String.isEmpty", 1, args.len())?;
                    let source = expect_string(args.into_iter().next().unwrap(), "String.isEmpty")?;
                    Ok(Value::Bool(source.is_empty()))
                }
                Expr::Ident(base) if base == "String" && field == "firstChar" => {
                    expect_arity("String.firstChar", 1, args.len())?;
                    let source =
                        expect_string(args.into_iter().next().unwrap(), "String.firstChar")?;
                    Ok(Value::String(
                        source
                            .chars()
                            .next()
                            .map(|ch| ch.to_string())
                            .unwrap_or_default(),
                    ))
                }
                Expr::Ident(base) if base == "String" && field == "afterFirstChar" => {
                    expect_arity("String.afterFirstChar", 1, args.len())?;
                    let source =
                        expect_string(args.into_iter().next().unwrap(), "String.afterFirstChar")?;
                    Ok(Value::String(source.chars().skip(1).collect()))
                }
                Expr::Ident(base) if base == "String" && field == "isWhitespace" => {
                    expect_arity("String.isWhitespace", 1, args.len())?;
                    let source =
                        expect_string(args.into_iter().next().unwrap(), "String.isWhitespace")?;
                    Ok(Value::Bool(
                        !source.is_empty() && source.chars().all(char::is_whitespace),
                    ))
                }
                Expr::Ident(base) if base == "String" && field == "isIdentifierStart" => {
                    expect_arity("String.isIdentifierStart", 1, args.len())?;
                    let source = expect_string(
                        args.into_iter().next().unwrap(),
                        "String.isIdentifierStart",
                    )?;
                    Ok(Value::Bool(
                        matches!(source.chars().next(), Some(ch) if ch.is_ascii_alphabetic() || ch == '_')
                            && source.chars().count() == 1,
                    ))
                }
                Expr::Ident(base) if base == "String" && field == "isIdentifierContinue" => {
                    expect_arity("String.isIdentifierContinue", 1, args.len())?;
                    let source = expect_string(
                        args.into_iter().next().unwrap(),
                        "String.isIdentifierContinue",
                    )?;
                    Ok(Value::Bool(
                        matches!(source.chars().next(), Some(ch) if ch.is_ascii_alphanumeric() || ch == '_')
                            && source.chars().count() == 1,
                    ))
                }
                Expr::Ident(base) if base == "String" && field == "isDigit" => {
                    expect_arity("String.isDigit", 1, args.len())?;
                    let source = expect_string(args.into_iter().next().unwrap(), "String.isDigit")?;
                    Ok(Value::Bool(
                        matches!(source.chars().next(), Some(ch) if ch.is_ascii_digit())
                            && source.chars().count() == 1,
                    ))
                }
                Expr::Ident(base) if base == "Json" && field == "object" => {
                    expect_arity("Json.object", 0, args.len())?;
                    Ok(Value::Json(Rc::new(RefCell::new(JsonValue::Object(
                        JsonMap::new(),
                    )))))
                }
                Expr::Ident(base) if base == "Json" && field == "array" => {
                    expect_arity("Json.array", 0, args.len())?;
                    Ok(Value::Json(Rc::new(RefCell::new(JsonValue::Array(
                        Vec::new(),
                    )))))
                }
                Expr::Ident(base) if base == "Json" && field == "parse" => {
                    expect_arity("Json.parse", 1, args.len())?;
                    let source = expect_string(args.into_iter().next().unwrap(), "Json.parse")?;
                    let value = serde_json::from_str(&source)
                        .map_err(|error| RuntimeError::new(format!("invalid JSON: {error}")))?;
                    Ok(Value::Json(Rc::new(RefCell::new(value))))
                }
                Expr::Ident(base) if base == "TokenBuffer" && field == "new" => {
                    expect_arity("TokenBuffer.new", 0, args.len())?;
                    Ok(Value::TokenBuffer(Rc::new(RefCell::new(
                        TokenBufferValue {
                            tokens: Vec::new(),
                            cursor: 0,
                            bytes: 0,
                        },
                    ))))
                }
                Expr::Ident(base) if base == "SourceCursor" && field == "new" => {
                    expect_arity("SourceCursor.new", 1, args.len())?;
                    let source =
                        expect_string(args.into_iter().next().unwrap(), "SourceCursor.new")?;
                    Ok(Value::SourceCursor(Rc::new(RefCell::new(
                        SourceCursorValue {
                            characters: source.chars().collect(),
                            cursor: 0,
                        },
                    ))))
                }
                Expr::Ident(base) if base == "TokenCursor" && field == "new" => {
                    expect_arity("TokenCursor.new", 1, args.len())?;
                    let tokens =
                        expect_string(args.into_iter().next().unwrap(), "TokenCursor.new")?;
                    Ok(Value::TokenCursor(Rc::new(RefCell::new(
                        TokenCursorValue {
                            tokens: tokens.lines().map(str::to_string).collect(),
                            cursor: 0,
                        },
                    ))))
                }
                Expr::Ident(base) if base == "Response" && field == "json" => {
                    expect_arity("Response.json", 1, args.len())?;
                    let body = expect_string(args.into_iter().next().unwrap(), "Response.json")?;
                    Ok(Value::Response(ResponseValue {
                        status: 200,
                        content_type: "application/json".to_string(),
                        body: ResponseBody::Text(body),
                    }))
                }
                Expr::Ident(base) if base == "Response" && field == "status" => {
                    expect_arity("Response.status", 2, args.len())?;
                    let mut args = args.into_iter();
                    let status = expect_number(args.next().unwrap(), "Response.status code")?;
                    if !(100..=599).contains(&status) {
                        return Err(RuntimeError::new(
                            "Response.status code must be 100 through 599",
                        ));
                    }
                    let body = expect_string(args.next().unwrap(), "Response.status body")?;
                    Ok(Value::Response(ResponseValue {
                        status: status as u16,
                        content_type: "application/json".to_string(),
                        body: ResponseBody::Text(body),
                    }))
                }
                Expr::Ident(base) if base == "Response" && field == "text" => {
                    expect_arity("Response.text", 1, args.len())?;
                    let body = expect_string(args.into_iter().next().unwrap(), "Response.text")?;
                    Ok(Value::Response(ResponseValue {
                        status: 200,
                        content_type: "text/plain; charset=utf-8".to_string(),
                        body: ResponseBody::Text(body),
                    }))
                }
                Expr::Ident(base) if base == "Response" && field == "html" => {
                    expect_arity("Response.html", 1, args.len())?;
                    let body = expect_string(args.into_iter().next().unwrap(), "Response.html")?;
                    Ok(Value::Response(ResponseValue {
                        status: 200,
                        content_type: "text/html; charset=utf-8".to_string(),
                        body: ResponseBody::Text(body),
                    }))
                }
                Expr::Ident(base) if base == "Response" && field == "file" => {
                    expect_arity("Response.file", 2, args.len())?;
                    let mut args = args.into_iter();
                    let path = expect_string(args.next().unwrap(), "Response.file path")?;
                    let content_type =
                        expect_string(args.next().unwrap(), "Response.file content type")?;
                    require_media_path(&path)?;
                    let bytes = fs::read(&path).map_err(|error| {
                        RuntimeError::new(format!("failed to read media file `{path}`: {error}"))
                    })?;
                    Ok(Value::Response(ResponseValue {
                        status: 200,
                        content_type,
                        body: ResponseBody::Binary(bytes),
                    }))
                }
                Expr::Ident(base) if base == "Response" && field == "redirect" => {
                    expect_arity("Response.redirect", 1, args.len())?;
                    let target =
                        expect_string(args.into_iter().next().unwrap(), "Response.redirect")?;
                    validate_redirect_target(&target)?;
                    Ok(Value::Response(ResponseValue {
                        status: 303,
                        content_type: "text/plain; charset=utf-8".to_string(),
                        body: ResponseBody::Redirect(target),
                    }))
                }
                Expr::Ident(base) if base == "LocalModel" && field == "ollama" => {
                    expect_arity("LocalModel.ollama", 1, args.len())?;
                    let model =
                        expect_string(args.into_iter().next().unwrap(), "LocalModel.ollama")?;
                    Ok(Value::LocalModel(LocalModelValue {
                        provider: LocalModelProvider::Ollama,
                        model,
                        endpoint: self.model_endpoint(),
                    }))
                }
                Expr::Ident(base) if base == "Model" && field == "require" => {
                    expect_arity("Model.require", 1, args.len())?;
                    let requested =
                        expect_string(args.into_iter().next().unwrap(), "Model.require")?;
                    let (dependency, digest) = self.resolve_model_dependency(&requested)?;
                    self.require_model(&dependency, digest.as_deref())
                }
                Expr::Ident(base) if base == "Model" && field == "active" => {
                    expect_arity("Model.active", 0, args.len())?;
                    Ok(Value::String(
                        self.options
                            .settings
                            .get("active_model")
                            .cloned()
                            .unwrap_or_else(|| "vision".to_string()),
                    ))
                }
                Expr::Ident(base) if base == "Model" && field == "available" => {
                    expect_arity("Model.available", 0, args.len())?;
                    let mut names = self
                        .options
                        .settings
                        .iter()
                        .filter(|(_, dependency)| dependency.starts_with("ollama://"))
                        .filter_map(|(key, _)| key.strip_prefix("model."))
                        .map(str::to_string)
                        .collect::<Vec<_>>();
                    names.sort();
                    Ok(Value::String(names.join(",")))
                }
                Expr::Ident(base) if base == "Model" && field == "dependency" => {
                    expect_arity("Model.dependency", 1, args.len())?;
                    let name = expect_string(args.into_iter().next().unwrap(), "Model.dependency")?;
                    self.model_dependency(&name).map(Value::String)
                }
                Expr::Ident(base) if base == "Model" && field == "use" => {
                    expect_arity("Model.use", 1, args.len())?;
                    let name = expect_string(args.into_iter().next().unwrap(), "Model.use")?;
                    let dependency = self.model_dependency(&name)?;
                    self.options
                        .settings
                        .insert("active_model".to_string(), name.clone());
                    self.options
                        .settings
                        .insert("vision_model".to_string(), dependency);
                    Ok(Value::String(name))
                }
                Expr::Ident(base) if base == "Config" && field == "get" => {
                    expect_arity("Config.get", 1, args.len())?;
                    let key = expect_string(args.into_iter().next().unwrap(), "Config.get")?;
                    self.options
                        .settings
                        .get(&key)
                        .cloned()
                        .map(Value::String)
                        .ok_or_else(|| RuntimeError::new(format!("unknown config key `{key}`")))
                }
                Expr::Ident(base) if base == "Config" && field == "set" => {
                    expect_arity("Config.set", 2, args.len())?;
                    let mut args = args.into_iter();
                    let key = expect_string(args.next().unwrap(), "Config.set key")?;
                    let value = expect_string(args.next().unwrap(), "Config.set value")?;
                    self.options.settings.insert(key, value);
                    Ok(Value::Unit)
                }
                Expr::Ident(base) if base == "Harness" && field == "name" => {
                    expect_arity("Harness.name", 0, args.len())?;
                    Ok(Value::String(
                        self.options
                            .harness_name
                            .clone()
                            .unwrap_or_else(|| "default".to_string()),
                    ))
                }
                Expr::Ident(base) if base == "Harness" && field == "activate" => {
                    expect_arity("Harness.activate", 1, args.len())?;
                    let path = expect_string(args.into_iter().next().unwrap(), "Harness.activate")?;
                    self.options = load_harness_context(&path)
                        .map_err(|error| RuntimeError::new(error.message))?
                        .into_runtime_options();
                    Ok(Value::String(
                        self.options
                            .harness_name
                            .clone()
                            .unwrap_or_else(|| path.to_string()),
                    ))
                }
                Expr::Ident(base) if base == "File" && field == "read" => {
                    expect_arity("File.read", 1, args.len())?;
                    let path = expect_string(args.into_iter().next().unwrap(), "File.read")?;
                    fs::read_to_string(&path)
                        .map(Value::String)
                        .map_err(|error| {
                            RuntimeError::new(format!("failed to read `{path}`: {error}"))
                        })
                }
                Expr::Ident(base) if base == "File" && field == "exists" => {
                    expect_arity("File.exists", 1, args.len())?;
                    let path = expect_string(args.into_iter().next().unwrap(), "File.exists")?;
                    Ok(Value::Bool(Path::new(&path).exists()))
                }
                Expr::Ident(base) if base == "Database" && field == "open" => {
                    expect_arity("Database.open", 1, args.len())?;
                    let locator = expect_string(args.into_iter().next().unwrap(), "Database.open")?;
                    database_open(&locator).map(Value::Database)
                }
                Expr::Ident(base) if base == "Compiler" && field == "lex" => {
                    expect_arity("Compiler.lex", 1, args.len())?;
                    let source = expect_string(args.into_iter().next().unwrap(), "Compiler.lex")?;
                    compiler_lex_summary(&source).map(Value::String)
                }
                Expr::Ident(base) if base == "Compiler" && field == "ast" => {
                    expect_arity("Compiler.ast", 1, args.len())?;
                    let source = expect_string(args.into_iter().next().unwrap(), "Compiler.ast")?;
                    compiler_ast_for_host(&source)
                        .map(Value::String)
                        .map_err(RuntimeError::new)
                }
                Expr::Ident(base) if base == "Compiler" && field == "lower" => {
                    expect_arity("Compiler.lower", 1, args.len())?;
                    let tokens = expect_string(args.into_iter().next().unwrap(), "Compiler.lower")?;
                    Ok(Value::String(compiler_lower_summary(&tokens)))
                }
                Expr::Ident(base) if base == "Compiler" && field == "typeCheck" => {
                    expect_arity("Compiler.typeCheck", 1, args.len())?;
                    let source =
                        expect_string(args.into_iter().next().unwrap(), "Compiler.typeCheck")?;
                    compiler_typecheck_for_host(&source)
                        .map(Value::String)
                        .map_err(RuntimeError::new)
                }
                Expr::Ident(base) if base == "Compiler" && field == "bytecode" => {
                    expect_arity("Compiler.bytecode", 1, args.len())?;
                    let source =
                        expect_string(args.into_iter().next().unwrap(), "Compiler.bytecode")?;
                    compiler_bytecode_for_host(&source)
                        .map(Value::String)
                        .map_err(RuntimeError::new)
                }
                Expr::Ident(base) if base == "Compiler" && field == "symbolIndex" => {
                    expect_arity("Compiler.symbolIndex", 1, args.len())?;
                    let path =
                        expect_string(args.into_iter().next().unwrap(), "Compiler.symbolIndex")?;
                    compiler_symbol_index_for_host(&path)
                        .map(Value::String)
                        .map_err(RuntimeError::new)
                }
                Expr::Ident(base) if base == "ImageModel" && field == "native" => {
                    expect_arity("ImageModel.native", 0, args.len())?;
                    Ok(Value::ImageModel(ImageModelValue {
                        provider: ImageModelProvider::Native,
                        model: "native".to_string(),
                    }))
                }
                Expr::Ident(base) if base == "ImageModel" && field == "require" => {
                    expect_arity("ImageModel.require", 1, args.len())?;
                    let name =
                        expect_string(args.into_iter().next().unwrap(), "ImageModel.require")?;
                    let dependency = self.model_dependency(&name)?;
                    self.require_image_model(&dependency)
                }
                Expr::Ident(base) if base == "ImageModel" && field == "available" => {
                    expect_arity("ImageModel.available", 0, args.len())?;
                    let mut names = self
                        .options
                        .settings
                        .iter()
                        .filter(|(_, dependency)| dependency.starts_with("diffusion://"))
                        .filter_map(|(key, _)| key.strip_prefix("model."))
                        .map(str::to_string)
                        .collect::<Vec<_>>();
                    names.sort();
                    Ok(Value::String(names.join(",")))
                }
                Expr::Ident(base) if base == "ImageModel" && field == "status" => {
                    expect_arity("ImageModel.status", 1, args.len())?;
                    let name =
                        expect_string(args.into_iter().next().unwrap(), "ImageModel.status")?;
                    self.image_model_status(&name).map(Value::String)
                }
                Expr::Ident(base) if base == "EmbeddingModel" && field == "require" => {
                    expect_arity("EmbeddingModel.require", 1, args.len())?;
                    let name =
                        expect_string(args.into_iter().next().unwrap(), "EmbeddingModel.require")?;
                    let dependency = self.model_dependency(&name)?;
                    let digest = self.model_expected_digest(&name)?;
                    self.require_embedding_model(&dependency, digest.as_deref())
                }
                Expr::Ident(base) if base == "EmbeddingModel" && field == "available" => {
                    expect_arity("EmbeddingModel.available", 0, args.len())?;
                    let mut names = self
                        .options
                        .settings
                        .iter()
                        .filter(|(_, dependency)| dependency.starts_with("embedding://"))
                        .filter_map(|(key, _)| key.strip_prefix("model."))
                        .map(str::to_string)
                        .collect::<Vec<_>>();
                    names.sort();
                    Ok(Value::String(names.join(",")))
                }
                Expr::Ident(base) if base == "EmbeddingModel" && field == "status" => {
                    expect_arity("EmbeddingModel.status", 1, args.len())?;
                    let name =
                        expect_string(args.into_iter().next().unwrap(), "EmbeddingModel.status")?;
                    self.embedding_model_status(&name).map(Value::String)
                }
                Expr::Ident(base) if base == "Tool" && field == "register" => {
                    expect_arity("Tool.register", 2, args.len())?;
                    let mut args = args.into_iter();
                    let name = expect_string(args.next().unwrap(), "Tool.register name")?;
                    let handler = expect_function(args.next().unwrap(), "Tool.register handler")?;
                    let handler = ToolHandler::Local(handler);
                    self.tools.insert(name.clone(), handler.clone());
                    Ok(Value::Tool(ToolValue { name, handler }))
                }
                Expr::Ident(base) if base == "Tool" && field == "registerRemote" => {
                    expect_arity("Tool.registerRemote", 3, args.len())?;
                    let mut args = args.into_iter();
                    let name = expect_string(args.next().unwrap(), "Tool.registerRemote name")?;
                    let address =
                        expect_string(args.next().unwrap(), "Tool.registerRemote address")?;
                    let path = expect_string(args.next().unwrap(), "Tool.registerRemote path")?;
                    self.require_allowed_outbound_address(&address)?;
                    validate_outbound_http_path(&path)?;
                    let handler = ToolHandler::Remote { address, path };
                    self.tools.insert(name.clone(), handler.clone());
                    Ok(Value::Tool(ToolValue { name, handler }))
                }
                Expr::Ident(base) if base == "Tool" && field == "available" => {
                    expect_arity("Tool.available", 0, args.len())?;
                    let mut names = self.tools.keys().cloned().collect::<Vec<_>>();
                    names.sort();
                    Ok(Value::String(names.join(",")))
                }
                Expr::Ident(base) if base == "Tool" && field == "named" => {
                    expect_arity("Tool.named", 1, args.len())?;
                    let name = expect_string(args.into_iter().next().unwrap(), "Tool.named")?;
                    let handler = self
                        .tools
                        .get(&name)
                        .cloned()
                        .ok_or_else(|| RuntimeError::new(format!("unknown tool `{name}`")))?;
                    Ok(Value::Tool(ToolValue { name, handler }))
                }
                Expr::Ident(base) if base == "Service" && field == "advertise" => {
                    expect_arity("Service.advertise", 2, args.len())?;
                    let mut args = args.into_iter();
                    let name = expect_string(args.next().unwrap(), "Service.advertise name")?;
                    let address = expect_string(args.next().unwrap(), "Service.advertise address")?;
                    validate_peer_name(&name)?;
                    validate_peer_address(&address)?;
                    let created_at = self
                        .services
                        .get(&name)
                        .map(|peer| peer.created_at)
                        .unwrap_or_else(now_epoch_ms);
                    let existing = self.services.get(&name);
                    let peer = PeerValue {
                        name: name.clone(),
                        address,
                        created_at,
                        updated_at: now_epoch_ms(),
                        healthy: existing.map(|peer| peer.healthy).unwrap_or(false),
                        last_status: existing.map(|peer| peer.last_status).unwrap_or(0),
                        last_error: existing
                            .map(|peer| peer.last_error.clone())
                            .unwrap_or_default(),
                        last_health_at: existing.map(|peer| peer.last_health_at).unwrap_or(0),
                    };
                    save_peer(&peer)?;
                    self.services.insert(name, peer.clone());
                    Ok(Value::Peer(peer))
                }
                Expr::Ident(base) if base == "Service" && field == "discover" => {
                    expect_arity("Service.discover", 1, args.len())?;
                    let name = expect_string(args.into_iter().next().unwrap(), "Service.discover")?;
                    let peer =
                        self.services.get(&name).cloned().ok_or_else(|| {
                            RuntimeError::new(format!("unknown service `{name}`"))
                        })?;
                    Ok(Value::Peer(peer))
                }
                Expr::Ident(base) if base == "Service" && field == "peers" => {
                    expect_arity("Service.peers", 0, args.len())?;
                    let mut names = self.services.keys().cloned().collect::<Vec<_>>();
                    names.sort();
                    Ok(Value::String(names.join(",")))
                }
                Expr::Ident(base) if base == "Service" && field == "registry" => {
                    expect_arity("Service.registry", 0, args.len())?;
                    Ok(Value::String(peer_registry_json(&self.services)))
                }
                Expr::Ident(base) if base == "Service" && field == "check" => {
                    expect_arity("Service.check", 1, args.len())?;
                    let name = expect_string(args.into_iter().next().unwrap(), "Service.check")?;
                    let peer =
                        self.services.get(&name).cloned().ok_or_else(|| {
                            RuntimeError::new(format!("unknown service `{name}`"))
                        })?;
                    Ok(Value::String(self.update_peer_health(peer)?))
                }
                Expr::Ident(base) if base == "Service" && field == "route" => {
                    expect_arity("Service.route", 1, args.len())?;
                    let policy = expect_string(args.into_iter().next().unwrap(), "Service.route")?;
                    self.route_peer(&policy).map(Value::Peer)
                }
                Expr::Ident(base) if base == "Job" && field == "start" => {
                    expect_arity("Job.start", 1, args.len())?;
                    let name = expect_string(args.into_iter().next().unwrap(), "Job.start")?;
                    let id = self.next_job_id;
                    self.next_job_id += 1;
                    let now = now_epoch_ms();
                    let job = JobValue {
                        id,
                        name,
                        status: JobStatus::Pending,
                        progress: 0,
                        stage: "queued".to_string(),
                        result: None,
                        on_complete: None,
                        created_at: now,
                        updated_at: now,
                    };
                    self.persist_job(&job)?;
                    Ok(Value::Job(job))
                }
                Expr::Ident(base) if base == "Job" && field == "list" => {
                    expect_arity("Job.list", 0, args.len())?;
                    Ok(Value::String(job_list_json(
                        None,
                        self.job_list_limit(),
                        self.job_list_max_limit(),
                    )?))
                }
                Expr::Ident(base) if base == "Job" && field == "summary" => {
                    expect_arity("Job.summary", 0, args.len())?;
                    Ok(Value::String(job_summary_json()?))
                }
                Expr::Ident(base) if base == "Job" && field == "listStatus" => {
                    expect_arity("Job.listStatus", 1, args.len())?;
                    let status = expect_string(args.into_iter().next().unwrap(), "Job.listStatus")?;
                    Ok(Value::String(job_list_json(
                        Some(parse_job_status(&status)?),
                        self.job_list_limit(),
                        self.job_list_max_limit(),
                    )?))
                }
                Expr::Ident(base) if base == "Job" && field == "status" => {
                    expect_arity("Job.status", 1, args.len())?;
                    let id = expect_job_id(args.into_iter().next().unwrap(), "Job.status")?;
                    let job = self.job_by_id(id)?;
                    Ok(Value::String(job_status_name(&job.status).to_string()))
                }
                Expr::Ident(base) if base == "Job" && field == "result" => {
                    expect_arity("Job.result", 1, args.len())?;
                    let id = expect_job_id(args.into_iter().next().unwrap(), "Job.result")?;
                    let job = self.job_by_id(id)?;
                    Ok(Value::String(job.result.clone().unwrap_or_default()))
                }
                Expr::Ident(base) if base == "Job" && field == "progress" => {
                    expect_arity("Job.progress", 1, args.len())?;
                    let id = expect_job_id(args.into_iter().next().unwrap(), "Job.progress")?;
                    let job = self.job_by_id(id)?;
                    Ok(Value::Number(job.progress))
                }
                Expr::Ident(base) if base == "Job" && field == "stage" => {
                    expect_arity("Job.stage", 1, args.len())?;
                    let id = expect_job_id(args.into_iter().next().unwrap(), "Job.stage")?;
                    let job = self.job_by_id(id)?;
                    Ok(Value::String(job.stage))
                }
                Expr::Ident(base) if base == "Job" && field == "json" => {
                    expect_arity("Job.json", 1, args.len())?;
                    let id = expect_job_id(args.into_iter().next().unwrap(), "Job.json")?;
                    let job = self.job_by_id(id)?;
                    Ok(Value::String(job_status_json(&job)))
                }
                Expr::Ident(base) if base == "Job" && field == "cancel" => {
                    expect_arity("Job.cancel", 1, args.len())?;
                    let id = expect_job_id(args.into_iter().next().unwrap(), "Job.cancel")?;
                    let job = cancel_persisted_job(id)?;
                    self.persist_job(&job)?;
                    Ok(Value::String(job_status_name(&job.status).to_string()))
                }
                Expr::Ident(base) if base == "Job" && field == "await" => {
                    expect_arity("Job.await", 1, args.len())?;
                    let id = expect_job_id(args.into_iter().next().unwrap(), "Job.await")?;
                    let job = self.await_job(id)?;
                    Ok(Value::String(job_status_name(&job.status).to_string()))
                }
                Expr::Ident(base) if base == "Media" && field == "saveBase64" => {
                    expect_arity("Media.saveBase64", 2, args.len())?;
                    let mut args = args.into_iter();
                    let data = expect_string(args.next().unwrap(), "Media.saveBase64 data")?;
                    let path = expect_string(args.next().unwrap(), "Media.saveBase64 path")?;
                    save_base64_media(&data, &path, self.max_media_bytes())?;
                    Ok(Value::String(path))
                }
                Expr::Ident(base) if base == "Media" && field == "saveBase64WithDelegate" => {
                    expect_arity("Media.saveBase64WithDelegate", 3, args.len())?;
                    let mut args = args.into_iter();
                    let data =
                        expect_string(args.next().unwrap(), "Media.saveBase64WithDelegate data")?;
                    let path =
                        expect_string(args.next().unwrap(), "Media.saveBase64WithDelegate path")?;
                    let delegate = args.next().unwrap();
                    self.notify_upload_delegate(
                        &delegate,
                        "uploadStarted:",
                        vec![("uploadStarted", Value::String(path.clone()))],
                    )?;
                    let bytes = save_base64_media(&data, &path, self.max_media_bytes())?;
                    self.notify_upload_delegate(
                        &delegate,
                        "uploadProgress:total:",
                        vec![
                            ("uploadProgress", Value::Number(bytes as i64)),
                            ("total", Value::Number(bytes as i64)),
                        ],
                    )?;
                    self.notify_upload_delegate(
                        &delegate,
                        "uploadFinished:",
                        vec![("uploadFinished", Value::String(path.clone()))],
                    )?;
                    Ok(Value::String(path))
                }
                Expr::Ident(base) if base == "Media" && field == "mime" => {
                    expect_arity("Media.mime", 1, args.len())?;
                    let path = expect_string(args.into_iter().next().unwrap(), "Media.mime")?;
                    Ok(Value::String(media_mime_type(&path).to_string()))
                }
                Expr::Ident(base) if base == "Http" && field == "post" => {
                    expect_arity("Http.post", 3, args.len())?;
                    let mut args = args.into_iter();
                    let address = expect_string(args.next().unwrap(), "Http.post address")?;
                    let path = expect_string(args.next().unwrap(), "Http.post path")?;
                    let body = expect_string(args.next().unwrap(), "Http.post body")?;
                    self.require_allowed_outbound_address(&address)?;
                    validate_outbound_http_path(&path)?;
                    if body.len() > self.max_request_bytes() {
                        return Err(RuntimeError::new(format!(
                            "Http.post body exceeds configured request limit of {} bytes",
                            self.max_request_bytes()
                        )));
                    }
                    let response = http_post(&address, &path, "application/json", body.as_bytes())?;
                    Ok(Value::Response(ResponseValue {
                        status: response.status,
                        content_type: "application/json".to_string(),
                        body: ResponseBody::Text(response.body),
                    }))
                }
                _ => Err(RuntimeError::new(format!(
                    "unknown static call `{}`",
                    callable_name(callee)
                ))),
            },
            _ => Err(RuntimeError::new(format!(
                "unsupported call target `{}`",
                callable_name(callee)
            ))),
        }
    }

    fn eval_selector_args(
        &mut self,
        selector: &Selector,
        scope: &mut Scope,
    ) -> Result<Vec<(String, Value)>, RuntimeError> {
        let mut args = Vec::new();

        for piece in &selector.pieces {
            if let Some(argument) = &piece.argument {
                args.push((piece.label.clone(), self.eval_expr(argument, scope)?));
            }
        }

        Ok(args)
    }

    fn construct_object(
        &mut self,
        class_name: &str,
        args: Vec<(String, Value)>,
    ) -> Result<Value, RuntimeError> {
        let class = *self
            .classes
            .get(class_name)
            .ok_or_else(|| RuntimeError::new(format!("unknown class `{class_name}`")))?;

        let initializer = class.members.iter().find_map(|member| match member {
            ClassMember::Init(init) => Some(init),
            _ => None,
        });
        let expected = initializer.map_or(0, |init| init.params.len());
        if args.len() != expected {
            return Err(RuntimeError::new(format!("`{class_name}` initializer expected {expected} arguments, got {}", args.len())));
        }

        let mut fields = HashMap::new();
        for member in &class.members {
            if let ClassMember::Field(field) = member {
                let value = match &field.default {
                    Some(default) => self.eval_expr(default, &mut Scope::default())?,
                    None => Value::Unit,
                };
                fields.insert(field.name.clone(), value);
            }
        }

        let object = Value::Object(ObjectValue {
            class_name: class.name.clone(),
            fields: Rc::new(RefCell::new(fields)),
        });

        if let Some(init) = initializer {
            let mut scope = Scope::default();
            scope.bindings.insert("self".to_string(), object.clone());

            for (param, (_, value)) in init.params.iter().zip(args) {
                scope.bindings.insert(param.name.clone(), value);
            }

            self.eval_block(&init.body, &mut scope)?;
        }

        Ok(object)
    }

    fn send_message(
        &mut self,
        receiver: Value,
        receiver_name: Option<&str>,
        selector: &Selector,
        scope: &mut Scope,
    ) -> Result<Value, RuntimeError> {
        match receiver {
            Value::Api(api) => return self.send_api_message(api, receiver_name, selector, scope),
            Value::LocalModel(model) => {
                return self.send_local_model_message(model, selector, scope);
            }
            Value::EmbeddingModel(model) => {
                return self.send_embedding_model_message(model, selector, scope);
            }
            Value::ImageModel(model) => {
                return self.send_image_model_message(model, selector, scope);
            }
            Value::Database(database) => {
                return self.send_database_message(database, receiver_name, selector, scope);
            }
            Value::Tool(tool) => return self.send_tool_message(tool, selector, scope),
            Value::Peer(peer) => return self.send_peer_message(peer, selector, scope),
            Value::Job(job) => return self.send_job_message(job, receiver_name, selector, scope),
            Value::Result(result) => return self.send_result_message(result, selector, scope),
            Value::Json(value) => {
                return self.send_json_message(value, receiver_name, selector, scope);
            }
            Value::TokenBuffer(value) => {
                return self.send_token_buffer_message(value, selector, scope);
            }
            Value::SourceCursor(value) => {
                return self.send_source_cursor_message(value, selector, scope);
            }
            Value::TokenCursor(value) => {
                return self.send_token_cursor_message(value, selector, scope);
            }
            Value::Request(request) => return self.send_request_message(request, selector),
            Value::Response(response) => return self.send_response_message(response, selector),
            Value::Object(object) => {
                self.send_object_message(object, receiver_name, selector, scope)
            }
            _ => Err(RuntimeError::new("message receiver must be an object")),
        }
    }

    fn send_source_cursor_message(
        &mut self,
        cursor: Rc<RefCell<SourceCursorValue>>,
        selector: &Selector,
        scope: &mut Scope,
    ) -> Result<Value, RuntimeError> {
        let name = selector_name(selector);
        let args = self.eval_selector_args(selector, scope)?;
        expect_arity(&format!("SourceCursor.{name}"), 0, args.len())?;
        let mut cursor = cursor.borrow_mut();
        match name.as_str() {
            "peek" => Ok(Value::String(
                cursor
                    .characters
                    .get(cursor.cursor)
                    .unwrap_or(&'\0')
                    .to_string(),
            )),
            "next" => {
                let character = cursor
                    .characters
                    .get(cursor.cursor)
                    .unwrap_or(&'\0')
                    .to_string();
                if cursor.cursor < cursor.characters.len() {
                    cursor.cursor += 1;
                }
                Ok(Value::String(character))
            }
            "isEmpty" => Ok(Value::Bool(cursor.cursor >= cursor.characters.len())),
            _ => Err(RuntimeError::new(format!(
                "unknown selector `{name}` on `SourceCursor`"
            ))),
        }
    }

    fn send_token_cursor_message(
        &mut self,
        cursor: Rc<RefCell<TokenCursorValue>>,
        selector: &Selector,
        scope: &mut Scope,
    ) -> Result<Value, RuntimeError> {
        let name = selector_name(selector);
        let args = self.eval_selector_args(selector, scope)?;
        let mut cursor = cursor.borrow_mut();
        match name.as_str() {
            "tokenAt:" => {
                expect_arity("TokenCursor.tokenAt:", 1, args.len())?;
                let offset =
                    expect_number(args.into_iter().next().unwrap().1, "TokenCursor.tokenAt:")?
                        .max(0) as usize;
                Ok(Value::String(
                    cursor
                        .tokens
                        .get(cursor.cursor.saturating_add(offset))
                        .cloned()
                        .unwrap_or_default(),
                ))
            }
            "callTokensAfter:" => {
                expect_arity("TokenCursor.callTokensAfter:", 1, args.len())?;
                let offset = expect_number(
                    args.into_iter().next().unwrap().1,
                    "TokenCursor.callTokensAfter:",
                )?
                .max(0) as usize;
                Ok(Value::String(token_cursor_call_tokens_at(&cursor, offset)))
            }
            "peek" => Ok(Value::String(
                cursor
                    .tokens
                    .get(cursor.cursor)
                    .cloned()
                    .unwrap_or_default(),
            )),
            "next" => {
                let token = cursor
                    .tokens
                    .get(cursor.cursor)
                    .cloned()
                    .unwrap_or_default();
                if cursor.cursor < cursor.tokens.len() {
                    cursor.cursor += 1;
                }
                Ok(Value::String(token))
            }
            "isEmpty" => Ok(Value::Bool(cursor.cursor >= cursor.tokens.len())),
            "remaining" => Ok(Value::String(cursor.tokens[cursor.cursor..].join("\n"))),
            "callTokens" => Ok(Value::String(token_cursor_call_tokens(&cursor))),
            _ => Err(RuntimeError::new(format!(
                "unknown selector `{name}` on `TokenCursor`"
            ))),
        }
    }

    fn send_token_buffer_message(
        &mut self,
        buffer: Rc<RefCell<TokenBufferValue>>,
        selector: &Selector,
        scope: &mut Scope,
    ) -> Result<Value, RuntimeError> {
        let name = selector_name(selector);
        let args = self.eval_selector_args(selector, scope)?;
        let mut buffer = buffer.borrow_mut();
        match name.as_str() {
            "append:" => {
                expect_arity("TokenBuffer.append", 1, args.len())?;
                let token =
                    expect_string(args.into_iter().next().unwrap().1, "TokenBuffer.append")?;
                append_token_buffer_token(&mut buffer, token).map_err(RuntimeError::new)?;
                Ok(Value::Unit)
            }
            "next" => {
                expect_arity("TokenBuffer.next", 0, args.len())?;
                let token = buffer
                    .tokens
                    .get(buffer.cursor)
                    .cloned()
                    .unwrap_or_default();
                if buffer.cursor < buffer.tokens.len() {
                    buffer.cursor += 1;
                }
                Ok(Value::String(token))
            }
            "reset" => {
                expect_arity("TokenBuffer.reset", 0, args.len())?;
                buffer.cursor = 0;
                Ok(Value::Unit)
            }
            "count" => {
                expect_arity("TokenBuffer.count", 0, args.len())?;
                Ok(Value::Number(buffer.tokens.len() as i64))
            }
            "isEmpty" => {
                expect_arity("TokenBuffer.isEmpty", 0, args.len())?;
                Ok(Value::Bool(buffer.cursor >= buffer.tokens.len()))
            }
            "join" => {
                expect_arity("TokenBuffer.join", 0, args.len())?;
                Ok(Value::String(buffer.tokens.join("\n")))
            }
            "text" => {
                expect_arity("TokenBuffer.text", 0, args.len())?;
                Ok(Value::String(buffer.tokens.concat()))
            }
            _ => Err(RuntimeError::new(format!(
                "unknown selector `{name}` on `TokenBuffer`"
            ))),
        }
    }

    fn send_result_message(
        &mut self,
        result: ResultValue,
        selector: &Selector,
        scope: &mut Scope,
    ) -> Result<Value, RuntimeError> {
        match selector_name(selector).as_str() {
            "isOk" => Ok(Value::Bool(result.value.is_some())),
            "isErr" => Ok(Value::Bool(result.error.is_some())),
            "valueOr:" => {
                let args = self.eval_selector_args(selector, scope)?;
                let fallback = expect_labeled_value(&args, "valueOr")?;
                Ok(result.value.map(|value| *value).unwrap_or(fallback))
            }
            "errorOr:" => {
                let args = self.eval_selector_args(selector, scope)?;
                let fallback = expect_labeled_value(&args, "errorOr")?;
                Ok(result.error.map(|error| *error).unwrap_or(fallback))
            }
            name => Err(RuntimeError::new(format!(
                "Result does not understand message `{name}`"
            ))),
        }
    }

    fn send_object_message(
        &mut self,
        object: ObjectValue,
        _receiver_name: Option<&str>,
        selector: &Selector,
        scope: &mut Scope,
    ) -> Result<Value, RuntimeError> {
        let class = *self
            .classes
            .get(object.class_name.as_str())
            .ok_or_else(|| RuntimeError::new(format!("unknown class `{}`", object.class_name)))?;

        let method = class
            .members
            .iter()
            .find_map(|member| match member {
                ClassMember::Message(method) if selector_matches(&method.selector, selector) => {
                    Some(method)
                }
                _ => None,
            })
            .ok_or_else(|| {
                RuntimeError::new(format!(
                    "unknown selector `{}` on `{}`",
                    selector_name(selector),
                    object.class_name
                ))
            })?;

        let args = self.eval_selector_args(selector, scope)?;
        let mut method_scope = Scope::default();
        method_scope
            .bindings
            .insert("self".to_string(), Value::Object(object));

        for (piece, (_, value)) in method.selector.pieces.iter().zip(args) {
            if let Some(param) = &piece.parameter {
                method_scope.bindings.insert(param.name.clone(), value);
            }
        }

        let result = match self.eval_block(&method.body, &mut method_scope)? {
            ControlFlow::Continue => Value::Unit,
            ControlFlow::Return(value) => value,
        };

        Ok(result)
    }

    fn notify_upload_delegate(
        &mut self,
        delegate: &Value,
        selector: &str,
        args: Vec<(&str, Value)>,
    ) -> Result<(), RuntimeError> {
        self.notify_object_delegate("upload delegate", delegate, selector, args)
    }

    fn notify_job_delegate(
        &mut self,
        delegate: &Value,
        selector: &str,
        args: Vec<(&str, Value)>,
    ) -> Result<(), RuntimeError> {
        self.notify_object_delegate("job delegate", delegate, selector, args)
    }

    fn notify_object_delegate(
        &mut self,
        delegate_kind: &str,
        delegate: &Value,
        selector: &str,
        args: Vec<(&str, Value)>,
    ) -> Result<(), RuntimeError> {
        let Value::Object(object) = delegate.clone() else {
            return Err(RuntimeError::new(format!(
                "{delegate_kind} must be an object, got {}",
                type_name(delegate)
            )));
        };

        self.send_object_message_with_values(
            delegate_kind,
            object,
            &selector_from_name(selector),
            args,
        )?;
        Ok(())
    }

    fn send_object_message_with_values(
        &mut self,
        delegate_kind: &str,
        object: ObjectValue,
        selector: &Selector,
        args: Vec<(&str, Value)>,
    ) -> Result<Value, RuntimeError> {
        let class = *self
            .classes
            .get(object.class_name.as_str())
            .ok_or_else(|| RuntimeError::new(format!("unknown class `{}`", object.class_name)))?;

        let method = class
            .members
            .iter()
            .find_map(|member| match member {
                ClassMember::Message(method) if selector_matches(&method.selector, selector) => {
                    Some(method)
                }
                _ => None,
            })
            .ok_or_else(|| {
                RuntimeError::new(format!(
                    "unknown selector `{}` on {delegate_kind} `{}`",
                    selector_name(selector),
                    object.class_name
                ))
            })?;

        let expected = method.selector.pieces.iter().filter(|piece| piece.parameter.is_some()).count();
        if args.len() != expected {
            return Err(RuntimeError::new(format!(
                "{delegate_kind} `{}` expected {expected} arguments, got {}",
                selector_name(selector), args.len()
            )));
        }
        let mut method_scope = Scope::default();
        method_scope
            .bindings
            .insert("self".to_string(), Value::Object(object));

        for (piece, (_, value)) in method.selector.pieces.iter().zip(args) {
            if let Some(param) = &piece.parameter {
                method_scope.bindings.insert(param.name.clone(), value);
            }
        }

        match self.eval_block(&method.body, &mut method_scope)? {
            ControlFlow::Continue => Ok(Value::Unit),
            ControlFlow::Return(value) => Ok(value),
        }
    }

    fn send_api_message(
        &mut self,
        mut api: ApiValue,
        receiver_name: Option<&str>,
        selector: &Selector,
        scope: &mut Scope,
    ) -> Result<Value, RuntimeError> {
        match selector_name(selector).as_str() {
            "get:use:" => {
                let args = self.eval_selector_args(selector, scope)?;
                let path = expect_labeled_string(&args, "get")?;
                let handler = expect_labeled_function(&args, "use")?;
                api.routes.push(Route {
                    method: "GET".to_string(),
                    path,
                    handler,
                });
                if let Some(receiver_name) = receiver_name {
                    scope
                        .bindings
                        .insert(receiver_name.to_string(), Value::Api(api));
                }
                Ok(Value::Unit)
            }
            "post:use:" => {
                let args = self.eval_selector_args(selector, scope)?;
                let path = expect_labeled_string(&args, "post")?;
                let handler = expect_labeled_function(&args, "use")?;
                api.routes.push(Route {
                    method: "POST".to_string(),
                    path,
                    handler,
                });
                if let Some(receiver_name) = receiver_name {
                    scope
                        .bindings
                        .insert(receiver_name.to_string(), Value::Api(api));
                }
                Ok(Value::Unit)
            }
            "put:use:" | "patch:use:" | "delete:use:" => {
                let args = self.eval_selector_args(selector, scope)?;
                let verb = selector_name(selector);
                let path = expect_labeled_string(&args, &verb[..verb.len() - 5])?;
                let handler = expect_labeled_function(&args, "use")?;
                let method = match verb.as_str() {
                    "put:use:" => "PUT",
                    "patch:use:" => "PATCH",
                    "delete:use:" => "DELETE",
                    _ => unreachable!("matched API route selector"),
                };
                api.routes.push(Route {
                    method: method.to_string(),
                    path,
                    handler,
                });
                if let Some(receiver_name) = receiver_name {
                    scope
                        .bindings
                        .insert(receiver_name.to_string(), Value::Api(api));
                }
                Ok(Value::Unit)
            }
            "listen:" => {
                let args = self.eval_selector_args(selector, scope)?;
                let port = expect_labeled_number(&args, "listen")?;
                self.listen(api, port)?;
                Ok(Value::Unit)
            }
            _ => Err(RuntimeError::new(format!(
                "unknown selector `{}` on `Api`",
                selector_name(selector)
            ))),
        }
    }

    fn send_request_message(
        &mut self,
        request: RequestValue,
        selector: &Selector,
    ) -> Result<Value, RuntimeError> {
        match selector_name(selector).as_str() {
            "method" => Ok(Value::String(request.method)),
            "path" => Ok(Value::String(request.path)),
            "body" => Ok(Value::String(request.body)),
            "header:" => {
                let args = self.eval_selector_args(selector, &mut Scope::default())?;
                let name = expect_labeled_string(&args, "header")?;
                Ok(Value::String(
                    request
                        .headers
                        .get(&name.to_ascii_lowercase())
                        .cloned()
                        .unwrap_or_default(),
                ))
            }
            "cookie:" => {
                let args = self.eval_selector_args(selector, &mut Scope::default())?;
                let name = expect_labeled_string(&args, "cookie")?;
                Ok(Value::String(
                    request_cookie(&request.headers, &name).unwrap_or_default(),
                ))
            }
            "form:" => {
                let args = self.eval_selector_args(selector, &mut Scope::default())?;
                let field = expect_labeled_string(&args, "form")?;
                Ok(Value::String(
                    form_value(&request.body, &field).unwrap_or_default(),
                ))
            }
            "query:" => {
                let args = self.eval_selector_args(selector, &mut Scope::default())?;
                let key = expect_labeled_string(&args, "query")?;
                Ok(Value::String(
                    query_param(&request.path, &key).unwrap_or_default(),
                ))
            }
            "param:" => {
                let args = self.eval_selector_args(selector, &mut Scope::default())?;
                let name = expect_labeled_string(&args, "param")?;
                Ok(Value::String(
                    request.params.get(&name).cloned().unwrap_or_default(),
                ))
            }
            _ => Err(RuntimeError::new(format!(
                "unknown selector `{}` on `Request`",
                selector_name(selector)
            ))),
        }
    }

    fn send_json_message(
        &mut self,
        value: Rc<RefCell<JsonValue>>,
        _receiver_name: Option<&str>,
        selector: &Selector,
        scope: &mut Scope,
    ) -> Result<Value, RuntimeError> {
        let name = selector_name(selector);
        let args = self.eval_selector_args(selector, scope)?;

        match name.as_str() {
            "encode" => {
                expect_arity("Json.encode", 0, args.len())?;
                bounded_json_encode(&value.borrow()).map(Value::String)
            }
            "setString:value:" => {
                let key = expect_labeled_string(&args, "setString")?;
                let field = expect_labeled_string(&args, "value")?;
                self.update_json_object(value, key, JsonValue::String(field))
            }
            "setNumber:value:" => {
                let key = expect_labeled_string(&args, "setNumber")?;
                let field = expect_labeled_number(&args, "value")?;
                self.update_json_object(value, key, JsonValue::from(field))
            }
            "setBool:value:" => {
                let key = expect_labeled_string(&args, "setBool")?;
                let field = expect_labeled_bool(&args, "value")?;
                self.update_json_object(value, key, JsonValue::Bool(field))
            }
            "setJson:value:" => {
                let key = expect_labeled_string(&args, "setJson")?;
                let field = expect_labeled_json(&args, "value")?;
                self.update_json_object(value, key, field)
            }
            "appendString:" => {
                let field = expect_labeled_string(&args, "appendString")?;
                self.append_json_array(value, JsonValue::String(field))
            }
            "appendNumber:" => {
                let field = expect_labeled_number(&args, "appendNumber")?;
                self.append_json_array(value, JsonValue::from(field))
            }
            "appendJson:" => {
                let field = expect_labeled_json(&args, "appendJson")?;
                self.append_json_array(value, field)
            }
            "string:" => {
                let key = expect_labeled_string(&args, "string")?;
                let value = value.borrow();
                let field = json_field(&value, &key)?;
                field
                    .as_str()
                    .map(|value| Value::String(value.to_string()))
                    .ok_or_else(|| {
                        RuntimeError::new(format!("JSON field `{key}` must be a string"))
                    })
            }
            "number:" => {
                let key = expect_labeled_string(&args, "number")?;
                let value = value.borrow();
                let field = json_field(&value, &key)?;
                field.as_i64().map(Value::Number).ok_or_else(|| {
                    RuntimeError::new(format!("JSON field `{key}` must be an integer"))
                })
            }
            "bool:" => {
                let key = expect_labeled_string(&args, "bool")?;
                let value = value.borrow();
                let field = json_field(&value, &key)?;
                field
                    .as_bool()
                    .map(Value::Bool)
                    .ok_or_else(|| RuntimeError::new(format!("JSON field `{key}` must be a bool")))
            }
            "object:" => {
                let key = expect_labeled_string(&args, "object")?;
                let value = value.borrow();
                let field = json_field(&value, &key)?;
                if field.is_object() {
                    Ok(Value::Json(Rc::new(RefCell::new(field.clone()))))
                } else {
                    Err(RuntimeError::new(format!(
                        "JSON field `{key}` must be an object"
                    )))
                }
            }
            "array:" => {
                let key = expect_labeled_string(&args, "array")?;
                let value = value.borrow();
                let field = json_field(&value, &key)?;
                if field.is_array() {
                    bounded_json_encode(field).map(Value::String)
                } else {
                    Err(RuntimeError::new(format!(
                        "JSON field `{key}` must be an array"
                    )))
                }
            }
            _ => Err(RuntimeError::new(format!(
                "unknown selector `{name}` on `Json`"
            ))),
        }
    }

    fn update_json_object(
        &mut self,
        value: Rc<RefCell<JsonValue>>,
        key: String,
        field: JsonValue,
    ) -> Result<Value, RuntimeError> {
        let mut value = value.borrow_mut();
        let object = value.as_object_mut().ok_or_else(|| {
            RuntimeError::new("JSON setters require an object created by Json.object or Json.parse")
        })?;
        object.insert(key, field);
        Ok(Value::Unit)
    }

    fn append_json_array(
        &mut self,
        value: Rc<RefCell<JsonValue>>,
        field: JsonValue,
    ) -> Result<Value, RuntimeError> {
        let mut value = value.borrow_mut();
        let array = value.as_array_mut().ok_or_else(|| {
            RuntimeError::new("JSON append requires an array created by Json.array or Json.parse")
        })?;
        array.push(field);
        Ok(Value::Unit)
    }

    fn send_local_model_message(
        &mut self,
        model: LocalModelValue,
        selector: &Selector,
        scope: &mut Scope,
    ) -> Result<Value, RuntimeError> {
        match selector_name(selector).as_str() {
            "complete:" => {
                let args = self.eval_selector_args(selector, scope)?;
                let prompt = expect_labeled_string(&args, "complete")?;
                let answer = self.complete_with_local_model(&model, &prompt, None)?;
                Ok(Value::String(answer))
            }
            "complete:image:" => {
                let args = self.eval_selector_args(selector, scope)?;
                let prompt = expect_labeled_string(&args, "complete")?;
                let image = expect_labeled_string(&args, "image")?;
                let answer = self.complete_with_local_model(&model, &prompt, Some(&image))?;
                Ok(Value::String(answer))
            }
            "completeJob:" => {
                let args = self.eval_selector_args(selector, scope)?;
                let prompt = expect_labeled_string(&args, "completeJob")?;
                self.enqueue_text_job(model, prompt, None).map(Value::Job)
            }
            "completeJob:image:" => {
                let args = self.eval_selector_args(selector, scope)?;
                let prompt = expect_labeled_string(&args, "completeJob")?;
                let image = expect_labeled_string(&args, "image")?;
                self.enqueue_text_job(model, prompt, Some(image))
                    .map(Value::Job)
            }
            "stream:" => {
                let args = self.eval_selector_args(selector, scope)?;
                let prompt = expect_labeled_string(&args, "stream")?;
                Ok(Value::Response(ResponseValue {
                    status: 200,
                    content_type: "text/plain; charset=utf-8".to_string(),
                    body: ResponseBody::OllamaStream(ModelStreamValue {
                        model,
                        prompt,
                        image: None,
                    }),
                }))
            }
            "stream:image:" => {
                let args = self.eval_selector_args(selector, scope)?;
                let prompt = expect_labeled_string(&args, "stream")?;
                let image = expect_labeled_string(&args, "image")?;
                Ok(Value::Response(ResponseValue {
                    status: 200,
                    content_type: "text/plain; charset=utf-8".to_string(),
                    body: ResponseBody::OllamaStream(ModelStreamValue {
                        model,
                        prompt,
                        image: Some(image),
                    }),
                }))
            }
            _ => Err(RuntimeError::new(format!(
                "unknown selector `{}` on `LocalModel`",
                selector_name(selector)
            ))),
        }
    }

    fn send_embedding_model_message(
        &mut self,
        model: EmbeddingModelValue,
        selector: &Selector,
        scope: &mut Scope,
    ) -> Result<Value, RuntimeError> {
        match selector_name(selector).as_str() {
            "embed:" => {
                let args = self.eval_selector_args(selector, scope)?;
                let text = expect_labeled_string(&args, "embed")?;
                self.embed_with_local_model(&model, &text)
                    .map(Value::String)
            }
            "embedJob:" => {
                let args = self.eval_selector_args(selector, scope)?;
                let text = expect_labeled_string(&args, "embedJob")?;
                self.enqueue_embedding_job(model, text).map(Value::Job)
            }
            _ => Err(RuntimeError::new(format!(
                "unknown selector `{}` on `EmbeddingModel`",
                selector_name(selector)
            ))),
        }
    }

    fn send_image_model_message(
        &mut self,
        model: ImageModelValue,
        selector: &Selector,
        scope: &mut Scope,
    ) -> Result<Value, RuntimeError> {
        match selector_name(selector).as_str() {
            "generate:" => {
                let args = self.eval_selector_args(selector, scope)?;
                let prompt = expect_labeled_string(&args, "generate")?;
                match self.generate_image(&model, &prompt) {
                    Ok(image) => Ok(Value::Response(ResponseValue {
                        status: 200,
                        content_type: "application/json".to_string(),
                        body: ResponseBody::Text(generated_image_response(&image)),
                    })),
                    Err(error) => Ok(Value::Response(ResponseValue {
                        status: 501,
                        content_type: "application/json".to_string(),
                        body: ResponseBody::Text(format!(
                            r#"{{"error":"{}","backend":"{}","status":"missing"}}"#,
                            escape_json_string(&error.message),
                            escape_json_string(image_backend_name(&model.provider))
                        )),
                    })),
                }
            }
            "enqueue:" => {
                let args = self.eval_selector_args(selector, scope)?;
                let prompt = expect_labeled_string(&args, "enqueue")?;
                self.enqueue_image_job(model, prompt).map(Value::Job)
            }
            "generateJob:delegate:" => {
                let args = self.eval_selector_args(selector, scope)?;
                let prompt = expect_labeled_string(&args, "generateJob")?;
                let delegate = expect_labeled_value(&args, "delegate")?;
                let id = self.next_job_id;
                self.next_job_id += 1;
                let now = now_epoch_ms();
                self.notify_job_delegate(
                    &delegate,
                    "imageJobStarted:",
                    vec![("imageJobStarted", Value::Number(id as i64))],
                )?;
                self.notify_job_delegate(
                    &delegate,
                    "imageJobProgress:stage:",
                    vec![
                        ("imageJobProgress", Value::Number(id as i64)),
                        ("stage", Value::String("validating".to_string())),
                    ],
                )?;
                self.notify_job_delegate(
                    &delegate,
                    "imageJobProgress:stage:",
                    vec![
                        ("imageJobProgress", Value::Number(id as i64)),
                        ("stage", Value::String("generating".to_string())),
                    ],
                )?;
                let (status, result) = match self.generate_image(&model, &prompt) {
                    Ok(image) => (JobStatus::Complete, image),
                    Err(error) => (JobStatus::Failed, error.message),
                };
                let job = JobValue {
                    id,
                    name: "image-generation".to_string(),
                    status: status.clone(),
                    progress: 100,
                    stage: "finished".to_string(),
                    result: Some(result.clone()),
                    on_complete: None,
                    created_at: now,
                    updated_at: now_epoch_ms(),
                };
                self.persist_job(&job)?;
                self.notify_job_delegate(
                    &delegate,
                    "imageJobFinished:status:",
                    vec![
                        ("imageJobFinished", Value::Number(id as i64)),
                        (
                            "status",
                            Value::String(job_status_name(&status).to_string()),
                        ),
                    ],
                )?;
                Ok(Value::Job(job))
            }
            _ => Err(RuntimeError::new(format!(
                "unknown selector `{}` on `ImageModel`",
                selector_name(selector)
            ))),
        }
    }

    fn send_database_message(
        &mut self,
        mut database: DatabaseValue,
        receiver_name: Option<&str>,
        selector: &Selector,
        scope: &mut Scope,
    ) -> Result<Value, RuntimeError> {
        match selector_name(selector).as_str() {
            "execute:parameters:" => {
                let args = self.eval_selector_args(selector, scope)?;
                let sql = expect_labeled_string(&args, "execute")?;
                let parameters = expect_labeled_string(&args, "parameters")?;
                database_execute(&database, &sql, &parameters)
                    .map(|count| Value::Number(count as i64))
            }
            "query:parameters:" => {
                let args = self.eval_selector_args(selector, scope)?;
                let sql = expect_labeled_string(&args, "query")?;
                let parameters = expect_labeled_string(&args, "parameters")?;
                database_query(&database, &sql, &parameters).map(Value::String)
            }
            "migrate:sql:" => {
                let args = self.eval_selector_args(selector, scope)?;
                let id = expect_labeled_string(&args, "migrate")?;
                let sql = expect_labeled_string(&args, "sql")?;
                database_migrate(&database, &id, &sql).map(Value::Bool)
            }
            "transaction:" => {
                let args = self.eval_selector_args(selector, scope)?;
                let statements = expect_labeled_string(&args, "transaction")?;
                database_transaction(&database, &statements)
                    .map(|count| Value::Number(count as i64))
            }
            "backup:" => {
                let args = self.eval_selector_args(selector, scope)?;
                let name = expect_labeled_string(&args, "backup")?;
                database_backup(&database, &name).map(Value::String)
            }
            "restore:" => {
                let args = self.eval_selector_args(selector, scope)?;
                let name = expect_labeled_string(&args, "restore")?;
                database_restore(&database, &name).map(Value::Bool)
            }
            "transitionOrder:from:to:" => {
                let args = self.eval_selector_args(selector, scope)?;
                let id = expect_labeled_string(&args, "transitionOrder")?;
                let from = expect_labeled_string(&args, "from")?;
                let to = expect_labeled_string(&args, "to")?;
                database_transition_order(&database, &id, &from, &to).map(Value::Bool)
            }
            "checkoutDetails:customer:" => {
                let args = self.eval_selector_args(selector, scope)?;
                let order_id = expect_labeled_string(&args, "checkoutDetails")?;
                let customer_id = expect_labeled_string(&args, "customer")?;
                database_checkout_details(&database, &order_id, &customer_id).map(Value::String)
            }
            "addCartItem:customer:product:quantity:" => {
                let args = self.eval_selector_args(selector, scope)?;
                let cart_id = expect_labeled_string(&args, "addCartItem")?;
                let customer_id = expect_labeled_string(&args, "customer")?;
                let product_id = expect_labeled_string(&args, "product")?;
                let quantity = expect_labeled_number(&args, "quantity")?;
                database_add_cart_item(&database, &cart_id, &customer_id, &product_id, quantity)
                    .map(Value::Bool)
            }
            "prepareCheckout:customer:order:provider:" => {
                let args = self.eval_selector_args(selector, scope)?;
                let cart_id = expect_labeled_string(&args, "prepareCheckout")?;
                let customer_id = expect_labeled_string(&args, "customer")?;
                let order_id = expect_labeled_string(&args, "order")?;
                let provider = expect_labeled_string(&args, "provider")?;
                database_prepare_checkout(&database, &cart_id, &customer_id, &order_id, &provider)
                    .map(Value::String)
            }
            "reserveInventory:product:quantity:expiresAt:" => {
                let args = self.eval_selector_args(selector, scope)?;
                let order_id = expect_labeled_string(&args, "reserveInventory")?;
                let product_id = expect_labeled_string(&args, "product")?;
                let quantity = expect_labeled_number(&args, "quantity")?;
                let expires_at = expect_labeled_number(&args, "expiresAt")?;
                database_reserve_inventory(&database, &order_id, &product_id, quantity, expires_at)
                    .map(Value::Bool)
            }
            "releaseReservations:" => {
                let args = self.eval_selector_args(selector, scope)?;
                let order_id = expect_labeled_string(&args, "releaseReservations")?;
                database_release_reservations(&database, &order_id)
                    .map(|count| Value::Number(count as i64))
            }
            "releaseExpiredReservations:" => {
                let args = self.eval_selector_args(selector, scope)?;
                let now = expect_labeled_number(&args, "releaseExpiredReservations")?;
                database_release_expired_reservations(&database, now)
                    .map(|count| Value::Number(count as i64))
            }
            "consumeReservations:" => {
                let args = self.eval_selector_args(selector, scope)?;
                let order_id = expect_labeled_string(&args, "consumeReservations")?;
                database_consume_reservations(&database, &order_id)
                    .map(|count| Value::Number(count as i64))
            }
            "recordPaymentEvent:provider:order:eventType:payload:" => {
                let args = self.eval_selector_args(selector, scope)?;
                let event_id = expect_labeled_string(&args, "recordPaymentEvent")?;
                let provider = expect_labeled_string(&args, "provider")?;
                let order_id = expect_labeled_string(&args, "order")?;
                let event_type = expect_labeled_string(&args, "eventType")?;
                let payload = expect_labeled_string(&args, "payload")?;
                database_record_payment_event(
                    &database,
                    &event_id,
                    &provider,
                    &order_id,
                    &event_type,
                    &payload,
                )
                .map(Value::Bool)
            }
            "finalizePayment:provider:order:event:payload:" => {
                let args = self.eval_selector_args(selector, scope)?;
                let event_id = expect_labeled_string(&args, "finalizePayment")?;
                let provider = expect_labeled_string(&args, "provider")?;
                let order_id = expect_labeled_string(&args, "order")?;
                let event_type = expect_labeled_string(&args, "event")?;
                let payload = expect_labeled_string(&args, "payload")?;
                database_finalize_payment(
                    &database,
                    &event_id,
                    &provider,
                    &order_id,
                    &event_type,
                    &payload,
                )
                .map(Value::Bool)
            }
            "finalizeRefund:provider:order:event:payload:" => {
                let args = self.eval_selector_args(selector, scope)?;
                let event_id = expect_labeled_string(&args, "finalizeRefund")?;
                let provider = expect_labeled_string(&args, "provider")?;
                let order_id = expect_labeled_string(&args, "order")?;
                let event_type = expect_labeled_string(&args, "event")?;
                let payload = expect_labeled_string(&args, "payload")?;
                database_finalize_refund(
                    &database,
                    &event_id,
                    &provider,
                    &order_id,
                    &event_type,
                    &payload,
                )
                .map(Value::Bool)
            }
            "locator" => Ok(Value::String(database.locator)),
            "close" => {
                database.closed = true;
                if let Some(receiver_name) = receiver_name {
                    scope
                        .bindings
                        .insert(receiver_name.to_string(), Value::Database(database));
                }
                Ok(Value::Unit)
            }
            _ => Err(RuntimeError::new(format!(
                "unknown selector `{}` on `Database`",
                selector_name(selector)
            ))),
        }
    }

    fn send_tool_message(
        &mut self,
        tool: ToolValue,
        selector: &Selector,
        scope: &mut Scope,
    ) -> Result<Value, RuntimeError> {
        match selector_name(selector).as_str() {
            "name" => Ok(Value::String(tool.name)),
            "invoke:" => {
                let args = self.eval_selector_args(selector, scope)?;
                let input = expect_labeled_string(&args, "invoke")?;
                match tool.handler {
                    ToolHandler::Local(handler) => {
                        self.call_function(&handler, vec![Value::String(input)])
                    }
                    ToolHandler::Remote { address, path } => {
                        let body = remote_tool_request_body(&input)?;
                        let response =
                            http_post(&address, &path, "application/json", body.as_bytes())?;
                        if !(200..300).contains(&response.status) {
                            return Err(RuntimeError::new(format!(
                                "remote tool `{}` returned HTTP {}",
                                tool.name, response.status
                            )));
                        }
                        Ok(Value::String(response.body))
                    }
                }
            }
            _ => Err(RuntimeError::new(format!(
                "unknown selector `{}` on `Tool`",
                selector_name(selector)
            ))),
        }
    }

    fn send_peer_message(
        &mut self,
        peer: PeerValue,
        selector: &Selector,
        scope: &mut Scope,
    ) -> Result<Value, RuntimeError> {
        match selector_name(selector).as_str() {
            "name" => Ok(Value::String(peer.name)),
            "address" => Ok(Value::String(peer.address)),
            "health" => Ok(Value::String(self.update_peer_health(peer)?)),
            "send:path:body:retries:" => {
                let args = self.eval_selector_args(selector, scope)?;
                let path = expect_labeled_string(&args, "path")?;
                let body = expect_labeled_string(&args, "body")?;
                let retries = expect_labeled_number(&args, "retries")?;
                Ok(Value::String(peer_send_json(&peer, &path, &body, retries)))
            }
            "routeJob:body:retries:delegate:" => {
                let args = self.eval_selector_args(selector, scope)?;
                let job = expect_labeled_string(&args, "routeJob")?;
                let body = expect_labeled_string(&args, "body")?;
                let retries = expect_labeled_number(&args, "retries")?;
                let delegate = expect_labeled_value(&args, "delegate")?;
                self.notify_job_delegate(
                    &delegate,
                    "peerAccepted:job:",
                    vec![
                        ("peerAccepted", Value::String(peer.address.clone())),
                        ("job", Value::String(job.clone())),
                    ],
                )?;
                let result = peer_send_json(&peer, "/jobs", &body, retries);
                if result.contains(r#""ok":true"#) {
                    self.notify_job_delegate(
                        &delegate,
                        "peerCompleted:job:result:",
                        vec![
                            ("peerCompleted", Value::String(peer.address)),
                            ("job", Value::String(job)),
                            ("result", Value::String(result.clone())),
                        ],
                    )?;
                } else {
                    self.notify_job_delegate(
                        &delegate,
                        "peerFailed:job:error:",
                        vec![
                            ("peerFailed", Value::String(peer.address)),
                            ("job", Value::String(job)),
                            ("error", Value::String(result.clone())),
                        ],
                    )?;
                }
                Ok(Value::String(result))
            }
            _ => Err(RuntimeError::new(format!(
                "unknown selector `{}` on `Peer`",
                selector_name(selector)
            ))),
        }
    }

    fn send_job_message(
        &mut self,
        mut job: JobValue,
        receiver_name: Option<&str>,
        selector: &Selector,
        scope: &mut Scope,
    ) -> Result<Value, RuntimeError> {
        match selector_name(selector).as_str() {
            "id" => Ok(Value::Number(job.id as i64)),
            "name" => Ok(Value::String(job.name.clone())),
            "status" => Ok(Value::String(job_status_name(&job.status).to_string())),
            "progress" => Ok(Value::Number(job.progress)),
            "stage" => Ok(Value::String(job.stage.clone())),
            "result" => Ok(Value::String(job.result.clone().unwrap_or_default())),
            "onComplete:" => {
                let args = self.eval_selector_args(selector, scope)?;
                let handler = expect_labeled_function(&args, "onComplete")?;
                job.on_complete = Some(handler);
                job.updated_at = now_epoch_ms();
                self.persist_job(&job)?;
                if let Some(receiver_name) = receiver_name {
                    scope
                        .bindings
                        .insert(receiver_name.to_string(), Value::Job(job));
                }
                Ok(Value::Unit)
            }
            "finish:" => {
                let args = self.eval_selector_args(selector, scope)?;
                let result = expect_labeled_string(&args, "finish")?;
                job.status = JobStatus::Complete;
                job.result = Some(result);
                job.updated_at = now_epoch_ms();
                let callback = job.on_complete.clone();
                self.persist_job(&job)?;
                if let Some(receiver_name) = receiver_name {
                    scope
                        .bindings
                        .insert(receiver_name.to_string(), Value::Job(job.clone()));
                }
                if let Some(callback) = callback {
                    self.call_function(&callback, vec![Value::Job(job)])?;
                }
                Ok(Value::Unit)
            }
            _ => Err(RuntimeError::new(format!(
                "unknown selector `{}` on `Job`",
                selector_name(selector)
            ))),
        }
    }

    fn generate_image(
        &mut self,
        model: &ImageModelValue,
        prompt: &str,
    ) -> Result<String, RuntimeError> {
        generate_image_for_worker(model, prompt)
    }

    fn require_image_model(&mut self, dependency: &str) -> Result<Value, RuntimeError> {
        let Some(model_path) = dependency.strip_prefix("diffusion://onnx/") else {
            return Err(RuntimeError::new(format!(
                "unsupported image model dependency `{dependency}`; expected `diffusion://onnx/<model-path>`"
            )));
        };

        let path = Path::new(model_path);
        if !path.exists() {
            return Err(RuntimeError::new(format!(
                "ONNX diffusion model `{model_path}` is not installed; expected a local model directory at `{model_path}`"
            )));
        }

        Ok(Value::ImageModel(ImageModelValue {
            provider: ImageModelProvider::Onnx,
            model: model_path.to_string(),
        }))
    }

    fn image_model_status(&self, name: &str) -> Result<String, RuntimeError> {
        let dependency = self.model_dependency(name)?;
        let Some(model_path) = dependency.strip_prefix("diffusion://onnx/") else {
            return Ok(format!(
                r#"{{"name":"{}","ready":false,"backend":"unsupported","dependency":"{}","error":"unsupported image model dependency"}}"#,
                escape_json_string(name),
                escape_json_string(&dependency)
            ));
        };

        let path = Path::new(model_path);
        if !path.exists() {
            return Ok(format!(
                r#"{{"name":"{}","ready":false,"backend":"onnx-diffusion","dependency":"{}","error":"model directory is missing"}}"#,
                escape_json_string(name),
                escape_json_string(&dependency)
            ));
        }

        let missing_files = missing_onnx_diffusion_files(path);

        if !missing_files.is_empty() {
            return Ok(format!(
                r#"{{"name":"{}","ready":false,"backend":"onnx-diffusion","dependency":"{}","modelPath":"{}","error":"missing ONNX model files","missing":"{}"}}"#,
                escape_json_string(name),
                escape_json_string(&dependency),
                escape_json_string(model_path),
                escape_json_string(&missing_files.join(","))
            ));
        }

        match check_onnx_executor(model_path) {
            Ok(()) => Ok(format!(
                r#"{{"name":"{}","ready":true,"backend":"onnx-diffusion","dependency":"{}","modelPath":"{}"}}"#,
                escape_json_string(name),
                escape_json_string(&dependency),
                escape_json_string(model_path)
            )),
            Err(error) => Ok(format!(
                r#"{{"name":"{}","ready":false,"backend":"onnx-diffusion","dependency":"{}","modelPath":"{}","error":"{}"}}"#,
                escape_json_string(name),
                escape_json_string(&dependency),
                escape_json_string(model_path),
                escape_json_string(&error.message)
            )),
        }
    }

    fn require_embedding_model(
        &mut self,
        dependency: &str,
        expected_digest: Option<&str>,
    ) -> Result<Value, RuntimeError> {
        let Some(model) = dependency.strip_prefix("embedding://ollama/") else {
            return Err(RuntimeError::new(format!(
                "unsupported embedding model dependency `{dependency}`; expected `embedding://ollama/<model-name>`"
            )));
        };

        let endpoint = self.model_endpoint();
        self.ensure_ollama_model(&endpoint, model, expected_digest)?;

        Ok(Value::EmbeddingModel(EmbeddingModelValue {
            provider: EmbeddingModelProvider::Ollama,
            model: model.to_string(),
            endpoint,
        }))
    }

    fn embedding_model_status(&self, name: &str) -> Result<String, RuntimeError> {
        let dependency = self.model_dependency(name)?;
        let Some(model) = dependency.strip_prefix("embedding://ollama/") else {
            return Ok(format!(
                r#"{{"name":"{}","ready":false,"backend":"unsupported","dependency":"{}","error":"unsupported embedding model dependency"}}"#,
                escape_json_string(name),
                escape_json_string(&dependency)
            ));
        };

        let endpoint = self.model_endpoint();
        match ollama_has_model(&endpoint, model) {
            Ok(true) => Ok(format!(
                r#"{{"name":"{}","ready":true,"backend":"ollama-embedding","dependency":"{}","model":"{}","endpoint":"{}"}}"#,
                escape_json_string(name),
                escape_json_string(&dependency),
                escape_json_string(model),
                escape_json_string(&endpoint)
            )),
            Ok(false) => Ok(format!(
                r#"{{"name":"{}","ready":false,"backend":"ollama-embedding","dependency":"{}","model":"{}","endpoint":"{}","error":"model is not fetched"}}"#,
                escape_json_string(name),
                escape_json_string(&dependency),
                escape_json_string(model),
                escape_json_string(&endpoint)
            )),
            Err(error) => Ok(format!(
                r#"{{"name":"{}","ready":false,"backend":"ollama-embedding","dependency":"{}","model":"{}","endpoint":"{}","error":"{}"}}"#,
                escape_json_string(name),
                escape_json_string(&dependency),
                escape_json_string(model),
                escape_json_string(&endpoint),
                escape_json_string(&error.message)
            )),
        }
    }

    fn require_model(
        &mut self,
        dependency: &str,
        expected_digest: Option<&str>,
    ) -> Result<Value, RuntimeError> {
        let Some(model) = dependency.strip_prefix("ollama://") else {
            return Err(RuntimeError::new(format!(
                "unsupported model dependency `{dependency}`; expected `ollama://model-name`"
            )));
        };

        let endpoint = self.model_endpoint();
        self.ensure_ollama_model(&endpoint, model, expected_digest)?;

        Ok(Value::LocalModel(LocalModelValue {
            provider: LocalModelProvider::Ollama,
            model: model.to_string(),
            endpoint,
        }))
    }

    fn model_dependency(&self, name: &str) -> Result<String, RuntimeError> {
        self.options
            .settings
            .get(&format!("model.{name}"))
            .cloned()
            .ok_or_else(|| RuntimeError::new(format!("unknown model `{name}`")))
    }

    fn model_expected_digest(&self, name: &str) -> Result<Option<String>, RuntimeError> {
        self.options
            .settings
            .get(&format!("model.{name}.digest"))
            .map(|digest| normalize_model_digest(digest))
            .transpose()
    }

    fn resolve_model_dependency(
        &self,
        requested: &str,
    ) -> Result<(String, Option<String>), RuntimeError> {
        if requested.starts_with("ollama://") {
            return Ok((requested.to_string(), None));
        }
        Ok((
            self.model_dependency(requested)?,
            self.model_expected_digest(requested)?,
        ))
    }

    fn ensure_ollama_model(
        &mut self,
        endpoint: &str,
        model: &str,
        expected_digest: Option<&str>,
    ) -> Result<(), RuntimeError> {
        let cache_key = model_cache_key(endpoint, model, expected_digest);
        if self.resolved_models.contains(&cache_key) {
            return Ok(());
        }

        if ollama_model_matches_digest(endpoint, model, expected_digest)? {
            self.resolved_models.insert(cache_key);
            return Ok(());
        }

        println!("Fetching model dependency ollama://{model}");
        let body = format!(
            r#"{{"name":"{}","stream":false}}"#,
            escape_json_string(model)
        );
        let response = http_post(endpoint, "/api/pull", "application/json", body.as_bytes())?;
        if response.status == 200 && ollama_model_matches_digest(endpoint, model, expected_digest)?
        {
            self.resolved_models.insert(cache_key);
            Ok(())
        } else {
            Err(RuntimeError::new(format!(
                "failed to fetch model dependency `ollama://{model}`: HTTP {} {}",
                response.status, response.body
            )))
        }
    }

    fn complete_with_local_model(
        &mut self,
        model: &LocalModelValue,
        prompt: &str,
        image: Option<&str>,
    ) -> Result<String, RuntimeError> {
        match model.provider {
            LocalModelProvider::Ollama => {
                let body = ollama_generate_body(&model.model, prompt, image, false);
                let response = ollama_post_with_retry(
                    &model.endpoint,
                    "/api/generate",
                    body.as_bytes(),
                    self.model_retry_attempts(),
                )?;

                if response.status != 200 {
                    return Err(RuntimeError::new(format!(
                        "Ollama returned HTTP {}: {}",
                        response.status, response.body
                    )));
                }

                extract_json_string_field(&response.body, "response").ok_or_else(|| {
                    RuntimeError::new("Ollama response did not include a string `response` field")
                })
            }
        }
    }

    fn embed_with_local_model(
        &mut self,
        model: &EmbeddingModelValue,
        text: &str,
    ) -> Result<String, RuntimeError> {
        match model.provider {
            EmbeddingModelProvider::Ollama => {
                let body = ollama_embedding_body(&model.model, text);
                let response = ollama_post_with_retry(
                    &model.endpoint,
                    "/api/embeddings",
                    body.as_bytes(),
                    self.model_retry_attempts(),
                )?;

                if response.status != 200 {
                    return Err(RuntimeError::new(format!(
                        "Ollama returned HTTP {}: {}",
                        response.status, response.body
                    )));
                }

                extract_json_array_field(&response.body, "embedding").ok_or_else(|| {
                    RuntimeError::new("Ollama response did not include an `embedding` array")
                })
            }
        }
    }

    fn send_response_message(
        &mut self,
        response: ResponseValue,
        selector: &Selector,
    ) -> Result<Value, RuntimeError> {
        match selector_name(selector).as_str() {
            "withCookie:value:" => {
                let args = self.eval_selector_args(selector, &mut Scope::default())?;
                let name = expect_labeled_string(&args, "withCookie")?;
                let value = expect_labeled_string(&args, "value")?;
                let set_cookie = secure_session_cookie(&name, &value)?;
                Ok(Value::Response(ResponseValue {
                    status: response.status,
                    content_type: response.content_type,
                    body: ResponseBody::Cookie {
                        body: Box::new(response.body),
                        set_cookie,
                    },
                }))
            }
            "send" => {
                let body = response_text(&response)?;
                self.capture_output(body.clone())?;
                println!("{body}");
                Ok(Value::Unit)
            }
            _ => Err(RuntimeError::new(format!(
                "unknown selector `{}` on `Response`",
                selector_name(selector)
            ))),
        }
    }

    fn session_secret(&self) -> Result<String, RuntimeError> {
        self.options
            .settings
            .get("session.secret")
            .filter(|secret| secret.len() >= 32)
            .cloned()
            .ok_or_else(|| {
                RuntimeError::new(
                    "session.secret must be an environment-backed value of at least 32 characters",
                )
            })
    }

    fn session_ttl_ms(&self) -> u64 {
        setting_usize(&self.options.settings, "session.ttl_ms", 86_400_000) as u64
    }

    fn csrf_ttl_ms(&self) -> u64 {
        setting_usize(&self.options.settings, "csrf.ttl_ms", 3_600_000) as u64
    }

    fn payment_webhook_secret(&self) -> Result<String, RuntimeError> {
        self.options
            .settings
            .get("payment.webhook_secret")
            .filter(|secret| secret.len() >= 32)
            .cloned()
            .ok_or_else(|| RuntimeError::new("payment.webhook_secret must be an environment-backed value of at least 32 characters"))
    }

    fn payment_webhook_tolerance_ms(&self) -> i64 {
        setting_usize(
            &self.options.settings,
            "payment.webhook_tolerance_ms",
            300_000,
        ) as i64
    }

    fn payment_checkout_origin(&self) -> Result<String, RuntimeError> {
        let origin = self
            .options
            .settings
            .get("payment.checkout_origin")
            .ok_or_else(|| RuntimeError::new("payment.checkout_origin must be configured"))?;
        normalize_payment_checkout_origin(origin)
    }

    fn payment_provider_api_url(&self) -> Result<String, RuntimeError> {
        let url = self
            .options
            .settings
            .get("payment.provider_api_url")
            .ok_or_else(|| RuntimeError::new("payment.provider_api_url must be configured"))?;
        normalize_payment_provider_api_url(url)
    }

    fn payment_provider_secret(&self) -> Result<String, RuntimeError> {
        self.options
            .settings
            .get("payment.provider_secret")
            .filter(|secret| secret.len() >= 16)
            .filter(|secret| is_valid_http_header_value(secret))
            .cloned()
            .ok_or_else(|| {
                RuntimeError::new(
                    "payment.provider_secret must be an environment-backed single-line value of at least 16 characters",
                )
            })
    }

    fn create_checkout_session(
        &self,
        order_id: &str,
        amount: i64,
        success_path: &str,
        cancel_path: &str,
    ) -> Result<String, RuntimeError> {
        let endpoint = self.payment_provider_api_url()?;
        let checkout_origin = self.payment_checkout_origin()?;
        let secret = self.payment_provider_secret()?;
        let body = checkout_request_body(order_id, amount, success_path, cancel_path)?;
        let authorization = format!("Bearer {secret}");
        let agent: Agent = Agent::config_builder()
            .timeout_global(Some(Duration::from_millis(
                self.server_write_timeout_ms() as u64
            )))
            .tls_config(
                TlsConfig::builder()
                    .root_certs(RootCerts::PlatformVerifier)
                    .build(),
            )
            .build()
            .new_agent();
        let mut response = agent
            .post(&endpoint)
            .header("Authorization", &authorization)
            .content_type("application/json")
            .send(&body)
            .map_err(|error| {
                RuntimeError::new(format!("payment provider checkout request failed: {error}"))
            })?;
        let status = response.status().as_u16();
        if !(200..300).contains(&status) {
            return Err(RuntimeError::new(format!(
                "payment provider checkout request returned status {status}"
            )));
        }
        let response_body = response
            .body_mut()
            .with_config()
            .limit(MAX_STRING_COMPOSITION_BYTES as u64)
            .read_to_string()
            .map_err(|error| {
                RuntimeError::new(format!("failed to read payment provider response: {error}"))
            })?;
        let response_json = serde_json::from_str::<JsonValue>(&response_body).map_err(|error| {
            RuntimeError::new(format!("payment provider returned invalid JSON: {error}"))
        })?;
        let target = response_json
            .get("url")
            .and_then(JsonValue::as_str)
            .ok_or_else(|| {
                RuntimeError::new("payment provider response must contain string field `url`")
            })?;
        validate_payment_checkout_target(target, &checkout_origin)?;
        Ok(target.to_string())
    }

    fn listen(&mut self, api: ApiValue, port: i64) -> Result<(), RuntimeError> {
        if !(0..=u16::MAX as i64).contains(&port) {
            return Err(RuntimeError::new(format!("invalid port `{port}`")));
        }

        let address = format!("127.0.0.1:{port}");
        let listener = TcpListener::bind(&address)
            .map_err(|error| RuntimeError::new(format!("failed to bind {address}: {error}")))?;
        println!("Objective Oxide API listening on http://{address}");

        for stream in listener.incoming() {
            match stream {
                Ok(stream) => {
                    if let Err(error) = self.handle_connection(stream, &api.routes) {
                        eprintln!("request error: {error}");
                    }
                }
                Err(error) => return Err(RuntimeError::new(format!("connection failed: {error}"))),
            }
        }

        Ok(())
    }

    fn handle_connection(
        &mut self,
        mut stream: TcpStream,
        routes: &[Route],
    ) -> Result<(), RuntimeError> {
        stream
            .set_read_timeout(Some(Duration::from_millis(
                self.server_read_timeout_ms() as u64
            )))
            .map_err(|error| RuntimeError::new(format!("failed to set read timeout: {error}")))?;
        stream
            .set_write_timeout(Some(Duration::from_millis(
                self.server_write_timeout_ms() as u64
            )))
            .map_err(|error| RuntimeError::new(format!("failed to set write timeout: {error}")))?;
        let client = stream
            .peer_addr()
            .map(|address| address.ip().to_string())
            .unwrap_or_else(|_| "unknown".to_string());
        if !self.allow_request_from(&client, unix_time_ms()) {
            let response = ResponseValue {
                status: 429,
                content_type: "application/json".to_string(),
                body: ResponseBody::Text(r#"{"error":"rate limit exceeded"}"#.to_string()),
            };
            self.record_http_response(response.status, response_body_len(&response));
            eprintln!(
                "{}",
                structured_request_log(
                    "UNKNOWN",
                    "",
                    response.status,
                    response_body_len(&response)
                )
            );
            return write_http_response(&mut stream, response);
        }
        let raw_request = match read_http_request(&mut stream, self.max_request_bytes()) {
            Ok(raw_request) => raw_request,
            Err(error) => {
                let response = request_error_response(&error.message);
                self.record_http_response(response.status, response_body_len(&response));
                eprintln!(
                    "{}",
                    structured_request_log(
                        "UNKNOWN",
                        "",
                        response.status,
                        response_body_len(&response)
                    )
                );
                return write_http_response(&mut stream, response);
            }
        };
        let mut request_line = raw_request.lines().next().unwrap_or("").split_whitespace();
        let method = request_line.next().unwrap_or("").to_string();
        let path = request_line.next().unwrap_or("").to_string();
        if method.is_empty() || path.is_empty() {
            let response = bad_request_response("malformed request line");
            self.record_http_response(response.status, response_body_len(&response));
            eprintln!(
                "{}",
                structured_request_log(
                    &method,
                    &path,
                    response.status,
                    response_body_len(&response)
                )
            );
            return write_http_response(&mut stream, response);
        }
        let body = parse_http_body(&raw_request);
        let headers = match parse_http_headers(&raw_request) {
            Ok(headers) => headers,
            Err(error) => {
                let response = bad_request_response(&error.message);
                self.record_http_response(response.status, response_body_len(&response));
                eprintln!(
                    "{}",
                    structured_request_log(
                        &method,
                        &path,
                        response.status,
                        response_body_len(&response)
                    )
                );
                return write_http_response(&mut stream, response);
            }
        };
        let route_path = path.split('?').next().unwrap_or(&path);

        let matched_route = routes
            .iter()
            .find(|route| route.method == method && route.path == route_path)
            .map(|route| (route.clone(), HashMap::new()))
            .or_else(|| {
                routes
                    .iter()
                    .filter(|route| route.method == method)
                    .find_map(|route| {
                        route_params(&route.path, route_path).map(|params| (route.clone(), params))
                    })
            });

        let response = if let Some((route, params)) = matched_route {
            let handler = route.handler.clone();
            match self.route_response_with_params(
                &handler,
                method.clone(),
                path.clone(),
                body,
                headers,
                params,
            ) {
                Ok(response) => response,
                Err(_) => internal_server_error_response(),
            }
        } else if method == "GET" && route_path == "/health" {
            health_response(routes.len())
        } else if let Some(response) = self.diagnostics_response(&method, route_path, &headers) {
            response
        } else if method == "GET" && route_path == "/jobs" {
            self.job_list_response(&path)
        } else if method == "GET" && route_path == "/jobs/summary" {
            self.job_summary_response()
        } else if method == "GET"
            && route_path.starts_with("/jobs/")
            && route_path.ends_with("/events")
        {
            self.job_event_response(route_path)
        } else if method == "GET" && route_path.starts_with("/jobs/") {
            self.job_response(route_path)
        } else if method == "GET" && route_path.starts_with("/media/") {
            media_response(route_path)
        } else {
            ResponseValue {
                status: 404,
                content_type: "text/plain; charset=utf-8".to_string(),
                body: ResponseBody::Text("not found".to_string()),
            }
        };

        self.record_http_response(response.status, response_body_len(&response));

        eprintln!(
            "{}",
            structured_request_log(
                &method,
                &path,
                response.status,
                response_body_len(&response)
            )
        );

        if matches!(
            &response.body,
            ResponseBody::OllamaStream(_) | ResponseBody::JobEventStream(_)
        ) {
            thread::spawn(move || {
                if let Err(error) = write_http_response(&mut stream, response) {
                    eprintln!("streaming response error: {error}");
                }
            });
            return Ok(());
        }

        write_http_response(&mut stream, response)
    }

    fn job_list_response(&mut self, path: &str) -> ResponseValue {
        let status_filter = query_param(path, "status");
        let parsed_status = match status_filter.as_deref() {
            Some(status) => match parse_job_status(status) {
                Ok(status) => Some(status),
                Err(error) => {
                    return ResponseValue {
                        status: 400,
                        content_type: "application/json".to_string(),
                        body: ResponseBody::Text(format!(
                            r#"{{"error":"{}"}}"#,
                            escape_json_string(&error.message)
                        )),
                    };
                }
            },
            None => None,
        };
        let requested_limit = query_param(path, "limit")
            .and_then(|limit| limit.parse::<usize>().ok())
            .filter(|limit| *limit > 0)
            .unwrap_or_else(|| self.job_list_limit());

        match job_list_json(parsed_status, requested_limit, self.job_list_max_limit()) {
            Ok(body) => ResponseValue {
                status: 200,
                content_type: "application/json".to_string(),
                body: ResponseBody::Text(body),
            },
            Err(error) => ResponseValue {
                status: 500,
                content_type: "application/json".to_string(),
                body: ResponseBody::Text(format!(
                    r#"{{"error":"{}"}}"#,
                    escape_json_string(&error.message)
                )),
            },
        }
    }

    fn peer_registry_response(&mut self) -> ResponseValue {
        ResponseValue {
            status: 200,
            content_type: "application/json".to_string(),
            body: ResponseBody::Text(peer_registry_json(&self.services)),
        }
    }

    fn record_http_response(&mut self, status: u16, bytes: usize) {
        self.server_metrics.requests_total = self.server_metrics.requests_total.saturating_add(1);
        self.server_metrics.response_bytes_total = self
            .server_metrics
            .response_bytes_total
            .saturating_add(bytes as u64);
        match status / 100 {
            2 => {
                self.server_metrics.responses_2xx =
                    self.server_metrics.responses_2xx.saturating_add(1)
            }
            3 => {
                self.server_metrics.responses_3xx =
                    self.server_metrics.responses_3xx.saturating_add(1)
            }
            4 => {
                self.server_metrics.responses_4xx =
                    self.server_metrics.responses_4xx.saturating_add(1)
            }
            _ => {
                self.server_metrics.responses_5xx =
                    self.server_metrics.responses_5xx.saturating_add(1)
            }
        }
    }

    fn diagnostics_response(
        &mut self,
        method: &str,
        route_path: &str,
        headers: &HashMap<String, String>,
    ) -> Option<ResponseValue> {
        if method != "GET" || !matches!(route_path, "/metrics" | "/peers" | "/peers/health") {
            return None;
        }
        if !self.allows_diagnostics(headers) {
            return Some(not_found_response());
        }
        Some(match route_path {
            "/metrics" => self.metrics_response(),
            "/peers" => self.peer_registry_response(),
            "/peers/health" => self.peer_health_response(),
            _ => return None,
        })
    }

    fn metrics_response(&self) -> ResponseValue {
        let active_jobs = active_job_count(&self.jobs).unwrap_or(0);
        let metrics = &self.server_metrics;
        ResponseValue {
            status: 200,
            content_type: "text/plain; version=0.0.4; charset=utf-8".to_string(),
            body: ResponseBody::Text(format!(
                "# TYPE objective_oxide_http_requests_total counter\nobjective_oxide_http_requests_total {}\n# TYPE objective_oxide_http_responses_total counter\nobjective_oxide_http_responses_total{{status_class=\"2xx\"}} {}\nobjective_oxide_http_responses_total{{status_class=\"3xx\"}} {}\nobjective_oxide_http_responses_total{{status_class=\"4xx\"}} {}\nobjective_oxide_http_responses_total{{status_class=\"5xx\"}} {}\n# TYPE objective_oxide_http_response_bytes_total counter\nobjective_oxide_http_response_bytes_total {}\n# TYPE objective_oxide_runtime_uptime_seconds gauge\nobjective_oxide_runtime_uptime_seconds {}\n# TYPE objective_oxide_jobs_active gauge\nobjective_oxide_jobs_active {}\n",
                metrics.requests_total,
                metrics.responses_2xx,
                metrics.responses_3xx,
                metrics.responses_4xx,
                metrics.responses_5xx,
                metrics.response_bytes_total,
                metrics.started_at.elapsed().as_secs(),
                active_jobs,
            )),
        }
    }

    fn peer_health_response(&mut self) -> ResponseValue {
        let peers = self.services.values().cloned().collect::<Vec<_>>();
        for peer in peers {
            let _ = self.update_peer_health(peer);
        }
        ResponseValue {
            status: 200,
            content_type: "application/json".to_string(),
            body: ResponseBody::Text(peer_registry_json(&self.services)),
        }
    }

    fn update_peer_health(&mut self, mut peer: PeerValue) -> Result<String, RuntimeError> {
        let checked_at = now_epoch_ms();
        let health = peer_health_check(&peer);
        peer.healthy = health.healthy;
        peer.last_status = health.status.unwrap_or(0);
        peer.last_error = health.error.clone().unwrap_or_default();
        peer.last_health_at = checked_at;
        peer.updated_at = checked_at;
        save_peer(&peer)?;
        self.services.insert(peer.name.clone(), peer.clone());
        Ok(peer_health_json_from_result(&peer, &health))
    }

    fn route_peer(&mut self, policy: &str) -> Result<PeerValue, RuntimeError> {
        let mut peers = self.services.values().cloned().collect::<Vec<_>>();
        peers.sort_by(|left, right| {
            right
                .last_health_at
                .cmp(&left.last_health_at)
                .then_with(|| left.name.cmp(&right.name))
        });

        match policy {
            "first-healthy" => peers
                .into_iter()
                .find(|peer| self.peer_is_fresh_and_healthy(peer))
                .ok_or_else(|| RuntimeError::new("no healthy peers available")),
            "first" => peers
                .into_iter()
                .next()
                .ok_or_else(|| RuntimeError::new("no peers available")),
            "round-robin" => {
                let mut healthy = peers
                    .into_iter()
                    .filter(|peer| self.peer_is_fresh_and_healthy(peer))
                    .collect::<Vec<_>>();
                healthy.sort_by(|left, right| {
                    left.name
                        .cmp(&right.name)
                        .then_with(|| left.address.cmp(&right.address))
                });
                if healthy.is_empty() {
                    return Err(RuntimeError::new("no healthy peers available"));
                }
                let cursor = self.route_cursors.entry(policy.to_string()).or_insert(0);
                let peer = healthy[*cursor % healthy.len()].clone();
                *cursor = (*cursor + 1) % healthy.len();
                Ok(peer)
            }
            _ => Err(RuntimeError::new(format!(
                "unknown routing policy `{policy}`"
            ))),
        }
    }

    fn peer_is_fresh_and_healthy(&self, peer: &PeerValue) -> bool {
        peer.healthy
            && peer.last_health_at > 0
            && now_epoch_ms().saturating_sub(peer.last_health_at)
                <= self.server_peer_health_ttl_ms() as i64
    }

    fn job_summary_response(&mut self) -> ResponseValue {
        match job_summary_json() {
            Ok(body) => ResponseValue {
                status: 200,
                content_type: "application/json".to_string(),
                body: ResponseBody::Text(body),
            },
            Err(error) => ResponseValue {
                status: 500,
                content_type: "application/json".to_string(),
                body: ResponseBody::Text(format!(
                    r#"{{"error":"{}"}}"#,
                    escape_json_string(&error.message)
                )),
            },
        }
    }

    fn job_event_response(&mut self, path: &str) -> ResponseValue {
        let id_path = path
            .trim_start_matches("/jobs/")
            .trim_end_matches("/events")
            .split('?')
            .next()
            .unwrap_or("");
        let Ok(id) = id_path.parse::<u64>() else {
            return ResponseValue {
                status: 400,
                content_type: "application/json".to_string(),
                body: ResponseBody::Text(
                    r#"{"error":"job id must be a positive number"}"#.to_string(),
                ),
            };
        };

        ResponseValue {
            status: 200,
            content_type: "application/x-ndjson; charset=utf-8".to_string(),
            body: ResponseBody::JobEventStream(JobEventStreamValue {
                id,
                timeout_ms: self.job_stream_timeout_ms(),
                heartbeat_ms: self.job_stream_heartbeat_ms(),
            }),
        }
    }

    fn job_response(&mut self, path: &str) -> ResponseValue {
        let id_path = path
            .trim_start_matches("/jobs/")
            .split('?')
            .next()
            .unwrap_or("");
        let Ok(id) = id_path.parse::<u64>() else {
            return ResponseValue {
                status: 400,
                content_type: "application/json".to_string(),
                body: ResponseBody::Text(
                    r#"{"error":"job id must be a positive number"}"#.to_string(),
                ),
            };
        };

        match self.job_by_id(id) {
            Ok(job) => ResponseValue {
                status: 200,
                content_type: "application/json".to_string(),
                body: ResponseBody::Text(job_status_json(&job)),
            },
            Err(error) => ResponseValue {
                status: 404,
                content_type: "application/json".to_string(),
                body: ResponseBody::Text(format!(
                    r#"{{"error":"{}","id":{id}}}"#,
                    escape_json_string(&error.message)
                )),
            },
        }
    }

    #[cfg(test)]
    fn route_response(
        &mut self,
        handler: &str,
        method: String,
        path: String,
        body: String,
        headers: HashMap<String, String>,
    ) -> Result<ResponseValue, RuntimeError> {
        self.route_response_with_params(handler, method, path, body, headers, HashMap::new())
    }

    fn route_response_with_params(
        &mut self,
        handler: &str,
        method: String,
        path: String,
        body: String,
        headers: HashMap<String, String>,
        params: HashMap<String, String>,
    ) -> Result<ResponseValue, RuntimeError> {
        let function = self
            .functions
            .get(handler)
            .ok_or_else(|| RuntimeError::new(format!("unknown handler `{handler}`")))?;
        let args = if function.params.is_empty() {
            Vec::new()
        } else {
            vec![Value::Request(RequestValue {
                method,
                path,
                body,
                headers,
                params,
            })]
        };
        // A listener keeps main() on the stack, but each request has its own budget.
        let listener_depth = self.call_depth;
        let listener_stack = std::mem::take(&mut self.call_stack);
        let listener_steps = self.execution_steps;
        let listener_started_at = self.execution_started_at;
        self.call_depth = 0;
        let result = self.call_function(handler, args);
        self.call_depth = listener_depth;
        self.call_stack = listener_stack;
        self.execution_steps = listener_steps;
        self.execution_started_at = listener_started_at;
        normalize_response(result?)
    }

    fn assign(
        &mut self,
        target: &Expr,
        value: Value,
        scope: &mut Scope,
    ) -> Result<(), RuntimeError> {
        match target {
            Expr::Ident(name) => {
                if !scope.bindings.contains_key(name) {
                    return Err(RuntimeError::new(format!("unknown binding `{name}`")));
                }
                scope.bindings.insert(name.clone(), value);
                Ok(())
            }
            Expr::Member { base, field } => {
                let Value::Object(object) = self.eval_expr(base, scope)? else {
                    return Err(RuntimeError::new("field assignment target is not an object"));
                };

                let mut fields = object.fields.borrow_mut();
                if !fields.contains_key(field) {
                    return Err(RuntimeError::new(format!(
                        "unknown field `{}` on `{}`",
                        field, object.class_name
                    )));
                }

                fields.insert(field.clone(), value);
                Ok(())
            }
            _ => Err(RuntimeError::new("invalid assignment target")),
        }
    }
}

#[derive(Debug, Default)]
struct Scope {
    bindings: HashMap<String, Value>,
}

enum ControlFlow {
    Continue,
    Return(Value),
}

fn selector_matches(method: &MethodSelector, call: &Selector) -> bool {
    method.pieces.len() == call.pieces.len()
        && method
            .pieces
            .iter()
            .zip(&call.pieces)
            .all(|(method, call)| {
                method.label == call.label
                    && method.parameter.is_some() == call.argument.is_some()
            })
}

fn selector_name(selector: &Selector) -> String {
    selector
        .pieces
        .iter()
        .map(|piece| {
            if piece.argument.is_some() {
                format!("{}:", piece.label)
            } else {
                piece.label.clone()
            }
        })
        .collect::<Vec<_>>()
        .join("")
}

fn selector_from_name(name: &str) -> Selector {
    if !name.contains(':') {
        return Selector {
            pieces: vec![SelectorPiece {
                label: name.to_string(),
                argument: None,
            }],
        };
    }

    Selector {
        pieces: name
            .split(':')
            .filter(|piece| !piece.is_empty())
            .map(|piece| SelectorPiece {
                label: piece.to_string(),
                argument: Some(Expr::String(String::new())),
            })
            .collect(),
    }
}

pub fn compiler_lex_for_host(source: &str) -> Result<String, String> {
    compiler_lex_summary(source).map_err(|error| error.message)
}

pub fn compiler_lower_for_host(tokens: &str) -> String {
    compiler_lower_summary(tokens)
}

pub fn compiler_ast_for_host(source: &str) -> Result<String, String> {
    let program = parse_source_for_compiler(source)?;
    Ok(compiler_ast_summary(&program))
}

pub fn compiler_typecheck_for_host(source: &str) -> Result<String, String> {
    let program = parse_source_for_compiler(source)?;
    typecheck_program(&program).map_err(|error| error.message)
}

pub fn compiler_typecheck_file_for_host(path: &str, source: &str) -> Result<String, String> {
    let mut parser = Parser::new(source)
        .map_err(|error| diagnostic(path, error.line, error.column, "parse", &error.message))?;
    let program = parser
        .parse_program()
        .map_err(|error| diagnostic(path, error.line, error.column, "parse", &error.message))?;
    typecheck_program(&program).map_err(|error| {
        let (line, column) = typecheck_location(source, &error.message).unwrap_or((1, 1));
        diagnostic(path, line, column, "typecheck", &error.message)
    })
}

pub fn compiler_typecheck_sources_for_host(sources: &[(&str, &str)]) -> Result<String, String> {
    let mut items = Vec::new();
    for (path, source) in sources {
        let mut program =
            parse_source_for_compiler(source).map_err(|message| format!("{path}: {message}"))?;
        items.append(&mut program.items);
    }
    typecheck_program(&Program { items }).map_err(|error| error.message)
}

pub fn compiler_typecheck_library_sources_for_host(
    sources: &[(&str, &str)],
) -> Result<String, String> {
    let mut items = Vec::new();
    for (path, source) in sources {
        let mut program =
            parse_source_for_compiler(source).map_err(|message| format!("{path}: {message}"))?;
        program
            .items
            .retain(|item| !matches!(item, Item::Function(function) if function.name == "main"));
        items.append(&mut program.items);
    }
    typecheck_program(&Program { items }).map_err(|error| error.message)
}

pub fn compiler_typecheck_import_graph_for_host(
    sources: &[(&str, &str)],
    entry_path: &str,
) -> Result<String, String> {
    let mut items = Vec::new();
    for (path, source) in sources {
        let mut program =
            parse_source_for_compiler(source).map_err(|message| format!("{path}: {message}"))?;
        if *path != entry_path {
            program.items.retain(
                |item| !matches!(item, Item::Function(function) if function.name == "main"),
            );
        }
        items.append(&mut program.items);
    }
    typecheck_program(&Program { items }).map_err(|error| error.message)
}

pub fn compiler_bytecode_for_host(source: &str) -> Result<String, String> {
    let program = parse_source_for_compiler(source)?;
    Ok(compiler_bytecode_summary(&program))
}

pub fn compiler_bytecode_import_graph_for_host(
    sources: &[(&str, &str)],
    entry_path: &str,
) -> Result<String, String> {
    let mut items = Vec::new();
    for (path, source) in sources {
        let mut program =
            parse_source_for_compiler(source).map_err(|message| format!("{path}: {message}"))?;
        if *path != entry_path {
            program.items.retain(
                |item| !matches!(item, Item::Function(function) if function.name == "main"),
            );
        }
        items.append(&mut program.items);
    }
    Ok(compiler_bytecode_summary(&Program { items }))
}

#[derive(Debug, Clone, PartialEq)]
enum BytecodeValue {
    Unit,
    Bool(bool),
    Number(i64),
    String(String),
    Json(Rc<RefCell<JsonValue>>),
    Api(Rc<RefCell<BytecodeApiValue>>),
    Request(BytecodeRequestValue),
    Response(BytecodeResponseValue),
    TokenBuffer(Rc<RefCell<TokenBufferValue>>),
    SourceCursor(Rc<RefCell<SourceCursorValue>>),
    TokenCursor(Rc<RefCell<TokenCursorValue>>),
    Database(Rc<RefCell<DatabaseValue>>),
    Job(Rc<RefCell<BytecodeJobValue>>),
    LocalModel(BytecodeLocalModelValue),
    EmbeddingModel(BytecodeEmbeddingModelValue),
    Function(String),
    Tool(String),
    Object(u64),
    Result {
        value: Option<Box<BytecodeValue>>,
        error: Option<Box<BytecodeValue>>,
    },
}

#[derive(Debug, Clone, PartialEq)]
struct BytecodeRoute {
    method: String,
    path: String,
    handler: String,
}

#[derive(Debug, Clone, PartialEq, Default)]
struct BytecodeApiValue {
    routes: Vec<BytecodeRoute>,
    listening_port: Option<i64>,
}

#[derive(Debug, Clone, PartialEq)]
struct BytecodeResponseValue {
    status: u16,
    content_type: String,
    body: String,
    cookies: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
struct BytecodeJobValue {
    id: u64,
    name: String,
    durable: bool,
    status: String,
    progress: i64,
    stage: String,
    result: String,
    on_complete: Option<String>,
    created_at: i64,
    updated_at: i64,
}

#[derive(Debug, Clone, PartialEq)]
struct BytecodeLocalModelValue {
    model: String,
    endpoint: String,
}

#[derive(Debug, Clone, PartialEq)]
struct BytecodeEmbeddingModelValue {
    model: String,
    endpoint: String,
}

const BYTECODE_REDIRECT_CONTENT_TYPE: &str = "application/x-objective-oxide-redirect";
const BYTECODE_FILE_CONTENT_TYPE_PREFIX: &str = "application/x-objective-oxide-file:";

#[derive(Debug, Clone, PartialEq, Default)]
struct BytecodeRequestValue {
    method: String,
    path: String,
    body: String,
    headers: HashMap<String, String>,
    params: HashMap<String, String>,
}

#[derive(Clone)]
struct BytecodeFunction {
    parameters: Vec<String>,
    instructions: Vec<String>,
    labels: HashMap<String, usize>,
    debug_location: Option<BytecodeDebugLocation>,
}

#[derive(Clone)]
struct BytecodeDebugLocation {
    path: String,
    line: usize,
}

#[derive(Clone)]
struct BytecodeClass {
    fields: HashMap<String, BytecodeValue>,
    init: Option<BytecodeFunction>,
    methods: HashMap<String, BytecodeFunction>,
}

struct BytecodeObject {
    class_name: String,
    fields: HashMap<String, BytecodeValue>,
}

#[derive(Clone)]
enum BytecodeToolHandler {
    Local(String),
    Remote { address: String, path: String },
}

struct BytecodeVm {
    functions: HashMap<String, BytecodeFunction>,
    classes: HashMap<String, BytecodeClass>,
    constants: Vec<BytecodeValue>,
    settings: HashMap<String, String>,
    harness_name: String,
    objects: HashMap<u64, BytecodeObject>,
    next_object_id: u64,
    call_depth: usize,
    max_call_depth: usize,
    call_stack: Vec<String>,
    instruction_steps: usize,
    max_instruction_steps: usize,
    execution_started_at: Instant,
    max_execution_duration: Duration,
    output: Vec<String>,
    output_bytes: usize,
    max_output_bytes: usize,
    tools: HashMap<String, BytecodeToolHandler>,
    apis: Vec<Rc<RefCell<BytecodeApiValue>>>,
    next_job_id: u64,
    jobs: HashMap<u64, Rc<RefCell<BytecodeJobValue>>>,
    resolved_models: HashSet<String>,
}

pub fn execute_bytecode_for_host(bytecode: &str) -> Result<Vec<String>, String> {
    execute_bytecode_for_host_with_settings(bytecode, HashMap::new())
}

pub fn execute_bytecode_for_host_with_settings(
    bytecode: &str,
    settings: HashMap<String, String>,
) -> Result<Vec<String>, String> {
    let mut vm = BytecodeVm::parse(bytecode, settings)?;
    vm.call("main", Vec::new())?;
    Ok(vm.output)
}

pub fn execute_bytecode_for_host_with_settings_and_call_depth(
    bytecode: &str,
    settings: HashMap<String, String>,
    max_call_depth: usize,
) -> Result<Vec<String>, String> {
    let mut vm = BytecodeVm::parse(bytecode, settings)?;
    vm.max_call_depth = max_call_depth;
    vm.call("main", Vec::new())?;
    Ok(vm.output)
}

pub fn execute_bytecode_main_string_for_host_with_settings_and_call_depth(
    bytecode: &str,
    settings: HashMap<String, String>,
    max_call_depth: usize,
) -> Result<String, String> {
    let mut vm = BytecodeVm::parse(bytecode, settings)?;
    vm.max_call_depth = max_call_depth;
    match vm.call("main", Vec::new())? {
        BytecodeValue::String(value) => Ok(value),
        value => Err(format!(
            "bytecode main returned {} instead of String",
            format_bytecode_value(&value)
        )),
    }
}

#[derive(Debug, Clone, Copy)]
struct BytecodeServerConfig {
    max_request_bytes: usize,
    read_timeout_ms: usize,
    write_timeout_ms: usize,
    rate_limit_requests: usize,
    rate_limit_window_ms: usize,
    rate_limit_buckets: usize,
}

impl BytecodeServerConfig {
    fn from_settings(settings: &HashMap<String, String>) -> Self {
        Self {
            max_request_bytes: setting_usize(
                settings,
                "server.max_request_bytes",
                MAX_REQUEST_BYTES,
            ),
            read_timeout_ms: setting_usize(
                settings,
                "server.read_timeout_ms",
                SERVER_READ_TIMEOUT_MS,
            ),
            write_timeout_ms: setting_usize(
                settings,
                "server.write_timeout_ms",
                SERVER_WRITE_TIMEOUT_MS,
            ),
            rate_limit_requests: setting_usize(
                settings,
                "server.rate_limit_requests",
                SERVER_RATE_LIMIT_REQUESTS,
            ),
            rate_limit_window_ms: setting_usize(
                settings,
                "server.rate_limit_window_ms",
                SERVER_RATE_LIMIT_WINDOW_MS,
            ),
            rate_limit_buckets: setting_usize(
                settings,
                "server.rate_limit_buckets",
                SERVER_RATE_LIMIT_BUCKETS,
            ),
        }
    }
}

/// Serve an API declared by executable Objective Oxide bytecode.
///
/// The bytecode VM owns route registration and handler dispatch. The bootstrap
/// host remains responsible for bounded HTTP framing and socket I/O.
pub fn serve_bytecode_for_host(
    bytecode: &str,
    settings: HashMap<String, String>,
) -> Result<(), String> {
    let config = BytecodeServerConfig::from_settings(&settings);
    let mut vm = BytecodeVm::parse(bytecode, settings)?;
    vm.call("main", Vec::new())?;
    let api = vm.latest_api()?;
    let port = api
        .borrow()
        .listening_port
        .ok_or_else(|| "bytecode API did not declare a listener port".to_string())?;
    let port = u16::try_from(port)
        .ok()
        .filter(|port| *port != 0)
        .ok_or_else(|| "bytecode API listener port is out of range".to_string())?;
    let address = format!("127.0.0.1:{port}");
    let listener = TcpListener::bind(&address)
        .map_err(|error| format!("failed to bind {address}: {error}"))?;
    println!("Objective Oxide compiled API listening on http://{address}");

    let mut request_buckets = HashMap::new();
    for stream in listener.incoming() {
        let stream = stream.map_err(|error| format!("connection failed: {error}"))?;
        if let Err(error) =
            handle_bytecode_connection(&mut vm, &api, stream, config, &mut request_buckets)
        {
            eprintln!("request error: {error}");
        }
    }
    Ok(())
}

fn handle_bytecode_connection(
    vm: &mut BytecodeVm,
    api: &Rc<RefCell<BytecodeApiValue>>,
    mut stream: TcpStream,
    config: BytecodeServerConfig,
    request_buckets: &mut HashMap<String, (u64, usize)>,
) -> Result<(), String> {
    stream
        .set_read_timeout(Some(Duration::from_millis(config.read_timeout_ms as u64)))
        .and_then(|_| {
            stream.set_write_timeout(Some(Duration::from_millis(config.write_timeout_ms as u64)))
        })
        .map_err(|error| format!("failed to configure request timeout: {error}"))?;
    let client = stream
        .peer_addr()
        .map(|address| address.ip().to_string())
        .unwrap_or_else(|_| "unknown".to_string());
    if !allow_bytecode_server_request(&client, config, request_buckets) {
        return write_bytecode_http_response(
            &mut stream,
            "UNKNOWN",
            "",
            ResponseValue {
                status: 429,
                content_type: "application/json".to_string(),
                body: ResponseBody::Text(r#"{"error":"rate limit exceeded"}"#.to_string()),
            },
        );
    }

    let raw_request = match read_http_request(&mut stream, config.max_request_bytes) {
        Ok(raw_request) => raw_request,
        Err(error) => {
            return write_bytecode_http_response(
                &mut stream,
                "UNKNOWN",
                "",
                request_error_response(&error.message),
            );
        }
    };
    let mut request_line = raw_request.lines().next().unwrap_or("").split_whitespace();
    let method = request_line.next().unwrap_or("").to_string();
    let path = request_line.next().unwrap_or("").to_string();
    if method.is_empty() || path.is_empty() {
        return write_bytecode_http_response(
            &mut stream,
            &method,
            &path,
            bad_request_response("malformed request line"),
        );
    }
    let headers = match parse_http_headers(&raw_request) {
        Ok(headers) => headers,
        Err(error) => {
            return write_bytecode_http_response(
                &mut stream,
                &method,
                &path,
                bad_request_response(&error.message),
            );
        }
    };
    let response = match vm.invoke_api_route(
        api,
        BytecodeRequestValue {
            method: method.clone(),
            path: path.clone(),
            body: parse_http_body(&raw_request),
            headers,
            params: HashMap::new(),
        },
    ) {
        Ok(response) => {
            let (content_type, mut body) =
                if response.content_type == BYTECODE_REDIRECT_CONTENT_TYPE {
                    (
                        "text/plain; charset=utf-8".to_string(),
                        ResponseBody::Redirect(response.body),
                    )
                } else if let Some(content_type) = response
                    .content_type
                    .strip_prefix(BYTECODE_FILE_CONTENT_TYPE_PREFIX)
                {
                    let bytes = fs::read(&response.body).map_err(|error| {
                        format!(
                            "failed to read compiled media file `{}`: {error}",
                            response.body
                        )
                    })?;
                    (content_type.to_string(), ResponseBody::Binary(bytes))
                } else {
                    (response.content_type, ResponseBody::Text(response.body))
                };
            for set_cookie in response.cookies.into_iter().rev() {
                body = ResponseBody::Cookie {
                    body: Box::new(body),
                    set_cookie,
                };
            }
            ResponseValue {
                status: response.status,
                content_type,
                body,
            }
        }
        Err(error) if error.starts_with("bytecode API has no ") => ResponseValue {
            status: 404,
            content_type: "text/plain; charset=utf-8".to_string(),
            body: ResponseBody::Text("not found".to_string()),
        },
        Err(_) => internal_server_error_response(),
    };
    write_bytecode_http_response(&mut stream, &method, &path, response)
}

fn allow_bytecode_server_request(
    client: &str,
    config: BytecodeServerConfig,
    request_buckets: &mut HashMap<String, (u64, usize)>,
) -> bool {
    let now = unix_time_ms();
    let window_start = now.saturating_sub(config.rate_limit_window_ms as u64);
    request_buckets.retain(|_, (started, _)| *started >= window_start);
    if !request_buckets.contains_key(client) && request_buckets.len() >= config.rate_limit_buckets {
        return false;
    }
    let entry = request_buckets
        .entry(client.to_string())
        .or_insert((now, 0));
    if now.saturating_sub(entry.0) >= config.rate_limit_window_ms as u64 {
        *entry = (now, 0);
    }
    if entry.1 >= config.rate_limit_requests {
        return false;
    }
    entry.1 += 1;
    true
}

fn write_bytecode_http_response(
    stream: &mut TcpStream,
    method: &str,
    path: &str,
    response: ResponseValue,
) -> Result<(), String> {
    let status = response.status;
    let bytes = response_body_len(&response);
    eprintln!("{}", structured_request_log(method, path, status, bytes));
    write_http_response(stream, response).map_err(|error| error.to_string())
}

impl BytecodeVm {
    fn parse(bytecode: &str, settings: HashMap<String, String>) -> Result<Self, String> {
        let mut functions = HashMap::new();
        let mut classes = HashMap::new();
        let lines = bytecode.lines().collect::<Vec<_>>();
        let module_header = parse_bytecode_module_header(&lines, &settings)?;
        let mut index = module_header.body_index;
        while index < lines.len() {
            let line = lines[index];
            if let Some(name) = line.strip_prefix("fn ") {
                index += 1;
                let mut function = parse_bytecode_function(&lines, &mut index, "end")?;
                function.debug_location = module_header.debug_locations.get(name).cloned();
                functions.insert(name.to_string(), function);
            } else if let Some(name) = line.strip_prefix("class ") {
                index += 1;
                classes.insert(
                    name.to_string(),
                    parse_bytecode_class(&lines, &mut index, &module_header.constants)?,
                );
            } else {
                index += 1;
            }
        }

        if !functions.contains_key("main") {
            return Err("bytecode has no main entry".to_string());
        }
        let max_instruction_steps = setting_usize(
            &settings,
            "runtime.max_instruction_steps",
            MAX_BYTECODE_INSTRUCTIONS,
        );
        let max_call_depth =
            setting_usize(&settings, "runtime.max_call_depth", MAX_BYTECODE_CALL_DEPTH);
        let max_output_bytes = setting_usize(
            &settings,
            "runtime.max_output_bytes",
            MAX_RUNTIME_OUTPUT_BYTES,
        );
        let max_execution_duration = Duration::from_millis(setting_usize(
            &settings,
            "runtime.max_execution_ms",
            MAX_RUNTIME_EXECUTION_MS,
        ) as u64);
        Ok(Self {
            functions,
            classes,
            constants: module_header.constants,
            settings,
            harness_name: "default".to_string(),
            objects: HashMap::new(),
            next_object_id: 1,
            call_depth: 0,
            max_call_depth,
            call_stack: Vec::new(),
            instruction_steps: 0,
            max_instruction_steps,
            execution_started_at: Instant::now(),
            max_execution_duration,
            output: Vec::new(),
            output_bytes: 0,
            max_output_bytes,
            tools: HashMap::new(),
            apis: Vec::new(),
            next_job_id: 1,
            jobs: HashMap::new(),
            resolved_models: HashSet::new(),
        })
    }

    fn capture_output(&mut self, text: String) -> Result<(), String> {
        let next_output_bytes = self.output_bytes.saturating_add(text.len());
        if next_output_bytes > self.max_output_bytes {
            return Err(format!(
                "runtime output budget exceeded (max {} bytes)",
                self.max_output_bytes
            ));
        }
        self.output_bytes = next_output_bytes;
        self.output.push(text);
        Ok(())
    }

    fn bytecode_model_endpoint(&self) -> String {
        self.settings
            .get("model.endpoint")
            .cloned()
            .unwrap_or_else(|| "127.0.0.1:11434".to_string())
    }

    fn bytecode_require_allowed_outbound_address(&self, address: &str) -> Result<(), String> {
        if !is_valid_outbound_address(address) {
            return Err(
                "outbound address must be an exact host:port without a scheme, path, or credentials"
                    .to_string(),
            );
        }
        let allowed = self
            .settings
            .get("network.allowed_hosts")
            .map(String::as_str)
            .unwrap_or_default()
            .split(',')
            .filter(|entry| !entry.is_empty());
        if allowed.into_iter().any(|entry| entry == address) {
            Ok(())
        } else {
            Err(format!(
                "outbound address `{address}` is not listed in network.allowed_hosts"
            ))
        }
    }

    fn bytecode_model_dependency(&self, name: &str) -> Result<String, String> {
        self.settings
            .get(&format!("model.{name}"))
            .cloned()
            .ok_or_else(|| format!("unknown model `{name}`"))
    }

    fn bytecode_model_expected_digest(&self, name: &str) -> Result<Option<String>, String> {
        self.settings
            .get(&format!("model.{name}.digest"))
            .map(|digest| normalize_model_digest(digest).map_err(|error| error.message))
            .transpose()
    }

    fn bytecode_require_ollama_model(
        &mut self,
        dependency: &str,
        expected_digest: Option<&str>,
        target: &str,
    ) -> Result<BytecodeLocalModelValue, String> {
        let Some(model) = dependency.strip_prefix("ollama://") else {
            return Err(format!(
                "unsupported model dependency `{dependency}`; expected `ollama://model-name`"
            ));
        };
        let endpoint = self.bytecode_model_endpoint();
        let cache_key = model_cache_key(&endpoint, model, expected_digest);
        if !self.resolved_models.contains(&cache_key) {
            if !ollama_model_matches_digest(&endpoint, model, expected_digest)
                .map_err(|error| error.message)?
            {
                let body = format!(
                    r#"{{\"name\":\"{}\",\"stream\":false}}"#,
                    escape_json_string(model)
                );
                let response =
                    http_post(&endpoint, "/api/pull", "application/json", body.as_bytes())
                        .map_err(|error| error.message)?;
                if response.status != 200
                    || !ollama_model_matches_digest(&endpoint, model, expected_digest)
                        .map_err(|error| error.message)?
                {
                    return Err(format!(
                        "failed to fetch model dependency `ollama://{model}` for `{target}`: HTTP {} {}",
                        response.status, response.body
                    ));
                }
            }
            self.resolved_models.insert(cache_key);
        }
        Ok(BytecodeLocalModelValue {
            model: model.to_string(),
            endpoint,
        })
    }

    fn start_bytecode_job(&mut self, name: &str) -> BytecodeValue {
        let id = self.next_job_id;
        self.next_job_id += 1;
        let now = now_epoch_ms();
        let job = Rc::new(RefCell::new(BytecodeJobValue {
            id,
            name: name.to_string(),
            durable: false,
            status: "pending".to_string(),
            progress: 0,
            stage: "queued".to_string(),
            result: String::new(),
            on_complete: None,
            created_at: now,
            updated_at: now,
        }));
        self.jobs.insert(id, job.clone());
        BytecodeValue::Job(job)
    }

    fn max_bytecode_active_jobs(&self) -> usize {
        setting_usize(&self.settings, "jobs.max_active", MAX_ACTIVE_JOBS)
    }

    fn model_retry_attempts(&self) -> usize {
        model_retry_attempts(&self.settings)
    }

    fn admit_bytecode_model_job(
        &mut self,
        name: &str,
    ) -> Result<(BytecodeValue, JobValue), String> {
        let _process_guard = job_admission_lock();
        let _file_guard = acquire_job_admission_file_lock().map_err(|error| error.message)?;
        let active_jobs = active_job_count(&HashMap::new()).map_err(|error| error.message)?;
        let max_active_jobs = self.max_bytecode_active_jobs();
        if active_jobs >= max_active_jobs {
            return Err(format!(
                "job queue is full: {active_jobs} active jobs, limit {max_active_jobs}"
            ));
        }
        let id = self.next_job_id.max(next_persisted_job_id());
        self.next_job_id = id + 1;
        let now = now_epoch_ms();
        let persisted = JobValue {
            id,
            name: name.to_string(),
            status: JobStatus::Pending,
            progress: 0,
            stage: "queued".to_string(),
            result: None,
            on_complete: None,
            created_at: now,
            updated_at: now,
        };
        save_job(&persisted).map_err(|error| error.message)?;
        let job = Rc::new(RefCell::new(BytecodeJobValue {
            id,
            name: name.to_string(),
            durable: true,
            status: "pending".to_string(),
            progress: 0,
            stage: "queued".to_string(),
            result: String::new(),
            on_complete: None,
            created_at: now,
            updated_at: now,
        }));
        self.jobs.insert(id, job.clone());
        Ok((BytecodeValue::Job(job), persisted))
    }

    fn enqueue_bytecode_text_job(
        &mut self,
        model: BytecodeLocalModelValue,
        prompt: String,
    ) -> Result<BytecodeValue, String> {
        let (job, worker_job) = self.admit_bytecode_model_job("text-completion")?;
        let retry_attempts = self.model_retry_attempts();
        let model = LocalModelValue {
            provider: LocalModelProvider::Ollama,
            model: model.model,
            endpoint: model.endpoint,
        };
        thread::spawn(move || {
            let Ok(Some(running)) = claim_worker_job(worker_job, 50, "completing") else {
                return;
            };
            let result = complete_with_model_value(&model, &prompt, None, retry_attempts)
                .map(|text| text_job_result(&model, &text));
            finish_worker_job(running, result);
        });
        Ok(job)
    }

    fn enqueue_bytecode_embedding_job(
        &mut self,
        model: BytecodeEmbeddingModelValue,
        text: String,
    ) -> Result<BytecodeValue, String> {
        let (job, worker_job) = self.admit_bytecode_model_job("embedding")?;
        let retry_attempts = self.model_retry_attempts();
        let model = EmbeddingModelValue {
            provider: EmbeddingModelProvider::Ollama,
            model: model.model,
            endpoint: model.endpoint,
        };
        thread::spawn(move || {
            let Ok(Some(running)) = claim_worker_job(worker_job, 50, "embedding") else {
                return;
            };
            let result = embed_with_model_value(&model, &text, retry_attempts)
                .map(|embedding| embedding_job_result(&model, &embedding));
            finish_worker_job(running, result);
        });
        Ok(job)
    }

    fn refresh_bytecode_job(&mut self, id: u64) -> Result<(), String> {
        let Some(value) = self.jobs.get(&id).cloned() else {
            return Ok(());
        };
        if !value.borrow().durable {
            return Ok(());
        }
        let Some(persisted) = load_job(id).map_err(|error| error.message)? else {
            return Ok(());
        };
        let mut job = value.borrow_mut();
        job.status = job_status_name(&persisted.status).to_string();
        job.progress = persisted.progress;
        job.stage = persisted.stage;
        job.result = persisted.result.unwrap_or_default();
        job.created_at = persisted.created_at;
        job.updated_at = persisted.updated_at;
        Ok(())
    }

    fn await_bytecode_job(&mut self, id: i64) -> Result<String, String> {
        let started = Instant::now();
        loop {
            let value = self.bytecode_job(id, "Job.await")?;
            let (status, handler) = {
                let mut job = value.borrow_mut();
                if matches!(job.status.as_str(), "complete" | "failed" | "canceled") {
                    (Some(job.status.clone()), job.on_complete.take())
                } else {
                    (None, None)
                }
            };
            if let Some(status) = status {
                if let Some(handler) = handler {
                    self.call(&handler, vec![BytecodeValue::Job(value)])?;
                }
                return Ok(status);
            }
            if started.elapsed() >= Duration::from_secs(30) {
                return Ok(self.bytecode_job(id, "Job.await")?.borrow().status.clone());
            }
            thread::sleep(Duration::from_millis(25));
        }
    }

    fn bytecode_job(
        &mut self,
        id: i64,
        target: &str,
    ) -> Result<Rc<RefCell<BytecodeJobValue>>, String> {
        let id = u64::try_from(id)
            .ok()
            .filter(|id| *id > 0)
            .ok_or_else(|| format!("bytecode `{target}` expected a positive job id"))?;
        self.refresh_bytecode_job(id)?;
        self.jobs
            .get(&id)
            .cloned()
            .ok_or_else(|| format!("unknown job `{id}`"))
    }

    fn call(&mut self, name: &str, args: Vec<BytecodeValue>) -> Result<BytecodeValue, String> {
        if self.call_depth == 0 {
            self.instruction_steps = 0;
            self.execution_started_at = Instant::now();
        }
        let function = self
            .functions
            .get(name)
            .cloned()
            .ok_or_else(|| format!("unknown bytecode function `{name}`"))?;
        self.execute_function(name, function, args, None)
    }

    fn execute_function(
        &mut self,
        name: &str,
        function: BytecodeFunction,
        args: Vec<BytecodeValue>,
        receiver: Option<BytecodeValue>,
    ) -> Result<BytecodeValue, String> {
        if self.call_depth >= self.max_call_depth {
            let mut trace = self
                .call_stack
                .iter()
                .rev()
                .take(8)
                .cloned()
                .collect::<Vec<_>>();
            trace.reverse();
            return Err(format!(
                "bytecode call depth exceeded (max {}); recent calls: {}",
                self.max_call_depth,
                trace.join(" -> ")
            ));
        }
        self.call_depth += 1;
        self.call_stack.push(name.to_string());
        let debug_location = function.debug_location.clone();
        let result = self.execute_function_unchecked(name, function, args, receiver);
        self.call_stack.pop();
        self.call_depth -= 1;
        if self
            .settings
            .get("runtime.debug_locations")
            .is_some_and(|value| value == "true")
        {
            if let Some(location) = debug_location {
                return result
                    .map_err(|error| format!("{error} at {}:{}", location.path, location.line));
            }
        }
        result
    }

    fn execute_function_unchecked(
        &mut self,
        name: &str,
        function: BytecodeFunction,
        args: Vec<BytecodeValue>,
        receiver: Option<BytecodeValue>,
    ) -> Result<BytecodeValue, String> {
        let instructions = function.instructions.clone();
        let labels = function.labels.clone();
        if function.parameters.len() != args.len() {
            return Err(format!(
                "bytecode `{name}` expected {} arguments, got {}",
                function.parameters.len(),
                args.len()
            ));
        }
        let mut locals = function
            .parameters
            .iter()
            .cloned()
            .zip(args)
            .collect::<HashMap<_, _>>();
        if let Some(receiver) = receiver {
            locals.insert("self".to_string(), receiver);
        }
        let mut stack = Vec::new();
        let mut pc = 0usize;

        while pc < instructions.len() {
            if self.execution_started_at.elapsed() >= self.max_execution_duration {
                let trace = self.call_stack.join(" -> ");
                return Err(format!(
                    "bytecode execution deadline exceeded (max {} ms) in `{name}` at instruction {pc}; calls: {trace}",
                    self.max_execution_duration.as_millis()
                ));
            }
            if self.instruction_steps >= self.max_instruction_steps {
                let trace = self.call_stack.join(" -> ");
                return Err(format!(
                    "bytecode instruction budget exceeded (max {}) in `{name}` at instruction {pc}; calls: {trace}",
                    self.max_instruction_steps
                ));
            }
            self.instruction_steps += 1;
            let instruction = &instructions[pc];
            if instruction.starts_with("label ") {
                pc += 1;
                continue;
            }
            if let Some(index) = instruction.strip_prefix("load_const ") {
                let index = index
                    .parse::<usize>()
                    .map_err(|_| format!("invalid bytecode constant index `{index}`"))?;
                stack.push(
                    self.constants
                        .get(index)
                        .cloned()
                        .ok_or_else(|| format!("unknown bytecode constant `{index}`"))?,
                );
            } else if let Some(value) = instruction.strip_prefix("push_string ") {
                let value = serde_json::from_str::<String>(value)
                    .map_err(|error| format!("invalid bytecode string: {error}"))?;
                stack.push(BytecodeValue::String(value));
            } else if let Some(value) = instruction.strip_prefix("push_bool ") {
                stack.push(BytecodeValue::Bool(
                    value
                        .parse::<bool>()
                        .map_err(|_| format!("invalid bytecode Bool `{value}`"))?,
                ));
            } else if let Some(value) = instruction.strip_prefix("push_number ") {
                stack.push(BytecodeValue::Number(
                    value
                        .parse::<i64>()
                        .map_err(|_| format!("invalid bytecode Number `{value}`"))?,
                ));
            } else if let Some(name) = instruction.strip_prefix("push_function ") {
                if self.functions.contains_key(name) {
                    stack.push(BytecodeValue::Function(name.to_string()));
                } else {
                    return Err(format!("unknown bytecode function `{name}`"));
                }
            } else if let Some(class) = instruction.strip_prefix("construct ") {
                let (class, arity) = bytecode_call(class)?;
                let args = pop_bytecode_args(&mut stack, arity, instruction)?;
                stack.push(self.construct_bytecode_object(class, args)?);
            } else if let Some(name) = instruction.strip_prefix("load_local ") {
                stack.push(
                    locals
                        .get(name)
                        .cloned()
                        .ok_or_else(|| format!("unknown bytecode local `{name}`"))?,
                );
            } else if let Some(field) = instruction.strip_prefix("load_field ") {
                let object = pop_bytecode_value(&mut stack, instruction)?;
                stack.push(self.bytecode_object_field(object, field)?);
            } else if let Some(name) = instruction.strip_prefix("store_local ") {
                locals.insert(
                    name.to_string(),
                    pop_bytecode_value(&mut stack, instruction)?,
                );
            } else if let Some(field) = instruction.strip_prefix("store_field ") {
                let object = pop_bytecode_value(&mut stack, instruction)?;
                let value = pop_bytecode_value(&mut stack, instruction)?;
                self.set_bytecode_object_field(object, field, value)?;
            } else if instruction == "pop" {
                pop_bytecode_value(&mut stack, instruction)?;
            } else if instruction == "return_unit" {
                return Ok(BytecodeValue::Unit);
            } else if instruction == "return_value" {
                return pop_bytecode_value(&mut stack, instruction);
            } else if instruction == "try_unwrap_or_return" {
                match pop_bytecode_value(&mut stack, instruction)? {
                    BytecodeValue::Result {
                        value: Some(value),
                        error: None,
                    } => stack.push(*value),
                    BytecodeValue::Result {
                        value: None,
                        error: Some(error),
                    } => {
                        return Ok(BytecodeValue::Result {
                            value: None,
                            error: Some(error),
                        });
                    }
                    _ => return Err("try_unwrap_or_return expected Result".to_string()),
                }
            } else if let Some(label) = instruction.strip_prefix("jump ") {
                pc = bytecode_label(&labels, label)?;
                continue;
            } else if let Some(label) = instruction.strip_prefix("jump_if_false ") {
                match pop_bytecode_value(&mut stack, instruction)? {
                    BytecodeValue::Bool(false) => {
                        pc = bytecode_label(&labels, label)?;
                        continue;
                    }
                    BytecodeValue::Bool(true) => {}
                    _ => return Err("jump_if_false expected Bool".to_string()),
                }
            } else if let Some(call) = instruction.strip_prefix("call ") {
                let (target, arity) = bytecode_call(call)?;
                let args = pop_bytecode_args(&mut stack, arity, instruction)
                    .map_err(|error| format!("{error} in `{name}` at instruction {pc}"))?;
                let value = if target == "println" {
                    let text = args
                        .iter()
                        .map(format_bytecode_value)
                        .collect::<Vec<_>>()
                        .join(" ");
                    self.capture_output(text)?;
                    BytecodeValue::Unit
                } else if target == "Result.ok" {
                    expect_bytecode_arity(target, 1, args.len())?;
                    BytecodeValue::Result {
                        value: Some(Box::new(args.into_iter().next().unwrap())),
                        error: None,
                    }
                } else if target == "Result.err" {
                    expect_bytecode_arity(target, 1, args.len())?;
                    BytecodeValue::Result {
                        value: None,
                        error: Some(Box::new(args.into_iter().next().unwrap())),
                    }
                } else if target == "Config.get" {
                    expect_bytecode_arity(target, 1, args.len())?;
                    let key = expect_bytecode_string(args.into_iter().next().unwrap(), target)?;
                    BytecodeValue::String(
                        self.settings
                            .get(&key)
                            .cloned()
                            .ok_or_else(|| format!("unknown config key `{key}`"))?,
                    )
                } else if target == "Config.set" {
                    expect_bytecode_arity(target, 2, args.len())?;
                    let mut args = args.into_iter();
                    let key = expect_bytecode_string(args.next().unwrap(), "Config.set key")?;
                    let value = expect_bytecode_string(args.next().unwrap(), "Config.set value")?;
                    self.settings.insert(key, value);
                    BytecodeValue::Unit
                } else if target == "Model.available" {
                    expect_bytecode_arity(target, 0, args.len())?;
                    let mut names = self
                        .settings
                        .iter()
                        .filter(|(_, dependency)| dependency.starts_with("ollama://"))
                        .filter_map(|(key, _)| key.strip_prefix("model."))
                        .map(str::to_string)
                        .collect::<Vec<_>>();
                    names.sort();
                    BytecodeValue::String(names.join(","))
                } else if target == "Model.require" {
                    expect_bytecode_arity(target, 1, args.len())?;
                    let requested =
                        expect_bytecode_string(args.into_iter().next().unwrap(), target)?;
                    let (dependency, digest) = if requested.starts_with("ollama://") {
                        (requested, None)
                    } else {
                        (
                            self.bytecode_model_dependency(&requested)?,
                            self.bytecode_model_expected_digest(&requested)?,
                        )
                    };
                    BytecodeValue::LocalModel(self.bytecode_require_ollama_model(
                        &dependency,
                        digest.as_deref(),
                        target,
                    )?)
                } else if target == "EmbeddingModel.require" {
                    expect_bytecode_arity(target, 1, args.len())?;
                    let name = expect_bytecode_string(args.into_iter().next().unwrap(), target)?;
                    let dependency = self.bytecode_model_dependency(&name)?;
                    let Some(model) = dependency.strip_prefix("embedding://ollama/") else {
                        return Err(format!(
                            "unsupported embedding model dependency `{dependency}`; expected `embedding://ollama/<model-name>`"
                        ));
                    };
                    let endpoint = self.bytecode_model_endpoint();
                    let digest = self.bytecode_model_expected_digest(&name)?;
                    let resolved = self.bytecode_require_ollama_model(
                        &format!("ollama://{model}"),
                        digest.as_deref(),
                        target,
                    )?;
                    BytecodeValue::EmbeddingModel(BytecodeEmbeddingModelValue {
                        model: resolved.model,
                        endpoint,
                    })
                } else if target == "Harness.name" {
                    expect_bytecode_arity(target, 0, args.len())?;
                    BytecodeValue::String(self.harness_name.clone())
                } else if target == "Harness.activate" {
                    expect_bytecode_arity(target, 1, args.len())?;
                    let path = expect_bytecode_string(args.into_iter().next().unwrap(), target)?;
                    let options = load_harness_context(&path)
                        .map_err(|error| error.message)?
                        .into_runtime_options();
                    self.harness_name = options.harness_name.unwrap_or_else(|| path.clone());
                    self.settings = options.settings;
                    BytecodeValue::String(self.harness_name.clone())
                } else if target == "Clock.now" {
                    expect_bytecode_arity(target, 0, args.len())?;
                    BytecodeValue::Number(now_epoch_ms())
                } else if target == "Id.new" {
                    expect_bytecode_arity(target, 0, args.len())?;
                    BytecodeValue::String(new_identifier())
                } else if target == "File.read" {
                    expect_bytecode_arity(target, 1, args.len())?;
                    let path = expect_bytecode_string(args.into_iter().next().unwrap(), target)?;
                    BytecodeValue::String(
                        fs::read_to_string(&path)
                            .map_err(|error| format!("failed to read `{path}`: {error}"))?,
                    )
                } else if target == "File.exists" {
                    expect_bytecode_arity(target, 1, args.len())?;
                    let path = expect_bytecode_string(args.into_iter().next().unwrap(), target)?;
                    BytecodeValue::Bool(Path::new(&path).exists())
                } else if target == "Database.open" {
                    expect_bytecode_arity(target, 1, args.len())?;
                    let locator = expect_bytecode_string(args.into_iter().next().unwrap(), target)?;
                    BytecodeValue::Database(Rc::new(RefCell::new(
                        database_open(&locator).map_err(|error| error.message)?,
                    )))
                } else if target == "Job.summary" {
                    expect_bytecode_arity(target, 0, args.len())?;
                    BytecodeValue::String(job_summary_json().map_err(|error| error.message)?)
                } else if target == "Job.start" {
                    expect_bytecode_arity(target, 1, args.len())?;
                    let name = expect_bytecode_string(args.into_iter().next().unwrap(), target)?;
                    self.start_bytecode_job(&name)
                } else if target == "Job.status" {
                    expect_bytecode_arity(target, 1, args.len())?;
                    let id = expect_bytecode_number(args.into_iter().next().unwrap(), target)?;
                    BytecodeValue::String(self.bytecode_job(id, target)?.borrow().status.clone())
                } else if target == "Job.result" {
                    expect_bytecode_arity(target, 1, args.len())?;
                    let id = expect_bytecode_number(args.into_iter().next().unwrap(), target)?;
                    BytecodeValue::String(self.bytecode_job(id, target)?.borrow().result.clone())
                } else if target == "Job.progress" {
                    expect_bytecode_arity(target, 1, args.len())?;
                    let id = expect_bytecode_number(args.into_iter().next().unwrap(), target)?;
                    BytecodeValue::Number(self.bytecode_job(id, target)?.borrow().progress)
                } else if target == "Job.stage" {
                    expect_bytecode_arity(target, 1, args.len())?;
                    let id = expect_bytecode_number(args.into_iter().next().unwrap(), target)?;
                    BytecodeValue::String(self.bytecode_job(id, target)?.borrow().stage.clone())
                } else if target == "Job.json" {
                    expect_bytecode_arity(target, 1, args.len())?;
                    let id = expect_bytecode_number(args.into_iter().next().unwrap(), target)?;
                    let job = self.bytecode_job(id, target)?;
                    let job = job.borrow();
                    BytecodeValue::String(format!(
                        r#"{{"id":{},"name":"{}","status":"{}","progress":{},"stage":"{}","result":"{}","createdAt":{},"updatedAt":{}}}"#,
                        job.id,
                        escape_json_string(&job.name),
                        escape_json_string(&job.status),
                        job.progress,
                        escape_json_string(&job.stage),
                        escape_json_string(&job.result),
                        job.created_at,
                        job.updated_at
                    ))
                } else if target == "Job.await" {
                    expect_bytecode_arity(target, 1, args.len())?;
                    let id = expect_bytecode_number(args.into_iter().next().unwrap(), target)?;
                    BytecodeValue::String(self.await_bytecode_job(id)?)
                } else if target == "Job.cancel" {
                    expect_bytecode_arity(target, 1, args.len())?;
                    let id = expect_bytecode_number(args.into_iter().next().unwrap(), target)?;
                    let job = self.bytecode_job(id, target)?;
                    let mut job = job.borrow_mut();
                    if job.status == "complete"
                        || job.status == "canceled"
                        || job.status == "failed"
                    {
                        return Err(format!("cannot cancel terminal job `{}`", job.id));
                    }
                    if job.durable {
                        let persisted =
                            cancel_persisted_job(job.id).map_err(|error| error.message)?;
                        job.progress = persisted.progress;
                        job.result = persisted.result.unwrap_or_default();
                        job.created_at = persisted.created_at;
                        job.updated_at = persisted.updated_at;
                    }
                    job.status = "canceled".to_string();
                    job.stage = "canceled".to_string();
                    job.updated_at = now_epoch_ms();
                    BytecodeValue::String(job.status.clone())
                } else if target == "String.concat" {
                    expect_bytecode_arity(target, 2, args.len())?;
                    let mut args = args.into_iter();
                    let left = expect_bytecode_string(args.next().unwrap(), target)
                        .map_err(|error| format!("{error} in `{name}` at instruction {pc}"))?;
                    let right = expect_bytecode_string(args.next().unwrap(), target)
                        .map_err(|error| format!("{error} in `{name}` at instruction {pc}"))?;
                    BytecodeValue::String(
                        bounded_string_concat(&left, &right).map_err(|error| error.message)?,
                    )
                } else if target == "String.firstLine" {
                    expect_bytecode_arity(target, 1, args.len())?;
                    let source = expect_bytecode_string(args.into_iter().next().unwrap(), target)?;
                    BytecodeValue::String(source.lines().next().unwrap_or_default().to_string())
                } else if target == "String.afterFirstLine" {
                    expect_bytecode_arity(target, 1, args.len())?;
                    let source = expect_bytecode_string(args.into_iter().next().unwrap(), target)?;
                    BytecodeValue::String(
                        source
                            .split_once('\n')
                            .map(|(_, rest)| rest)
                            .unwrap_or_default()
                            .to_string(),
                    )
                } else if target == "String.startsWith" {
                    expect_bytecode_arity(target, 2, args.len())?;
                    let mut args = args.into_iter();
                    let source = expect_bytecode_string(args.next().unwrap(), target)?;
                    let prefix = expect_bytecode_string(args.next().unwrap(), target)?;
                    BytecodeValue::Bool(source.starts_with(&prefix))
                } else if target == "String.equals" {
                    expect_bytecode_arity(target, 2, args.len())?;
                    let mut args = args.into_iter();
                    let left = expect_bytecode_string(args.next().unwrap(), target)?;
                    let right = expect_bytecode_string(args.next().unwrap(), target)?;
                    BytecodeValue::Bool(left == right)
                } else if target == "String.compare" {
                    expect_bytecode_arity(target, 2, args.len())?;
                    let mut args = args.into_iter();
                    let left = expect_bytecode_string(args.next().unwrap(), target)?;
                    let right = expect_bytecode_string(args.next().unwrap(), target)?;
                    BytecodeValue::Number(string_order(&left, &right))
                } else if target == "String.codepoint" {
                    expect_bytecode_arity(target, 1, args.len())?;
                    let text = expect_bytecode_string(args.into_iter().next().unwrap(), target)?;
                    BytecodeValue::Number(unicode_codepoint(&text).map_err(|error| error.message)?)
                } else if target == "String.fromCodepoint" {
                    expect_bytecode_arity(target, 1, args.len())?;
                    let value = expect_bytecode_number(args.into_iter().next().unwrap(), target)?;
                    BytecodeValue::String(unicode_from_codepoint(value).map_err(|error| error.message)?)
                } else if target == "String.isEmpty" {
                    expect_bytecode_arity(target, 1, args.len())?;
                    let source = expect_bytecode_string(args.into_iter().next().unwrap(), target)?;
                    BytecodeValue::Bool(source.is_empty())
                } else if target == "String.firstChar" {
                    expect_bytecode_arity(target, 1, args.len())?;
                    let source = expect_bytecode_string(args.into_iter().next().unwrap(), target)?;
                    BytecodeValue::String(
                        source
                            .chars()
                            .next()
                            .map(|ch| ch.to_string())
                            .unwrap_or_default(),
                    )
                } else if target == "String.afterFirstChar" {
                    expect_bytecode_arity(target, 1, args.len())?;
                    let source = expect_bytecode_string(args.into_iter().next().unwrap(), target)?;
                    BytecodeValue::String(source.chars().skip(1).collect())
                } else if target == "String.isWhitespace" {
                    expect_bytecode_arity(target, 1, args.len())?;
                    let source = expect_bytecode_string(args.into_iter().next().unwrap(), target)?;
                    BytecodeValue::Bool(
                        !source.is_empty() && source.chars().all(char::is_whitespace),
                    )
                } else if target == "String.isIdentifierStart" {
                    expect_bytecode_arity(target, 1, args.len())?;
                    let source = expect_bytecode_string(args.into_iter().next().unwrap(), target)?;
                    BytecodeValue::Bool(
                        matches!(source.chars().next(), Some(ch) if ch.is_ascii_alphabetic() || ch == '_')
                            && source.chars().count() == 1,
                    )
                } else if target == "String.isIdentifierContinue" {
                    expect_bytecode_arity(target, 1, args.len())?;
                    let source = expect_bytecode_string(args.into_iter().next().unwrap(), target)?;
                    BytecodeValue::Bool(
                        matches!(source.chars().next(), Some(ch) if ch.is_ascii_alphanumeric() || ch == '_')
                            && source.chars().count() == 1,
                    )
                } else if target == "String.isDigit" {
                    expect_bytecode_arity(target, 1, args.len())?;
                    let source = expect_bytecode_string(args.into_iter().next().unwrap(), target)?;
                    BytecodeValue::Bool(
                        matches!(source.chars().next(), Some(ch) if ch.is_ascii_digit())
                            && source.chars().count() == 1,
                    )
                } else if target == "Number.parse" {
                    expect_bytecode_arity(target, 1, args.len())?;
                    let value = expect_bytecode_string(args.into_iter().next().unwrap(), target)?;
                    BytecodeValue::Number(value.parse::<i64>().map_err(|_| {
                        format!("bytecode `{target}` could not parse `{value}` as Number")
                    })?)
                } else if target == "Number.parseOr" {
                    expect_bytecode_arity(target, 2, args.len())?;
                    let mut args = args.into_iter();
                    let source = expect_bytecode_string(args.next().unwrap(), target)?;
                    let fallback = expect_bytecode_number(args.next().unwrap(), target)?;
                    BytecodeValue::Number(source.parse::<i64>().unwrap_or(fallback))
                } else if target == "Number.toString" {
                    expect_bytecode_arity(target, 1, args.len())?;
                    let value = expect_bytecode_number(args.into_iter().next().unwrap(), target)?;
                    BytecodeValue::String(value.to_string())
                } else if target == "Number.isPositive" {
                    expect_bytecode_arity(target, 1, args.len())?;
                    let value = expect_bytecode_number(args.into_iter().next().unwrap(), target)?;
                    BytecodeValue::Bool(value > 0)
                } else if target == "Number.add" {
                    expect_bytecode_arity(target, 2, args.len())?;
                    let mut args = args.into_iter();
                    let left = expect_bytecode_number(args.next().unwrap(), target)?;
                    let right = expect_bytecode_number(args.next().unwrap(), target)?;
                    BytecodeValue::Number(left.saturating_add(right))
                } else if target == "Number.subtract" {
                    expect_bytecode_arity(target, 2, args.len())?;
                    let mut args = args.into_iter();
                    let left = expect_bytecode_number(args.next().unwrap(), target)?;
                    let right = expect_bytecode_number(args.next().unwrap(), target)?;
                    BytecodeValue::Number(left.saturating_sub(right))
                } else if target == "Json.object" {
                    expect_bytecode_arity(target, 0, args.len())?;
                    BytecodeValue::Json(Rc::new(RefCell::new(JsonValue::Object(JsonMap::new()))))
                } else if target == "Json.array" {
                    expect_bytecode_arity(target, 0, args.len())?;
                    BytecodeValue::Json(Rc::new(RefCell::new(JsonValue::Array(Vec::new()))))
                } else if target == "Json.parse" {
                    expect_bytecode_arity(target, 1, args.len())?;
                    let source = expect_bytecode_string(args.into_iter().next().unwrap(), target)?;
                    BytecodeValue::Json(Rc::new(RefCell::new(
                        serde_json::from_str(&source).map_err(|error| {
                            format!("bytecode `{target}` invalid JSON: {error}")
                        })?,
                    )))
                } else if target == "Api.new" {
                    expect_bytecode_arity(target, 0, args.len())?;
                    let api = Rc::new(RefCell::new(BytecodeApiValue::default()));
                    self.apis.push(api.clone());
                    BytecodeValue::Api(api)
                } else if target == "Response.json" {
                    expect_bytecode_arity(target, 1, args.len())?;
                    let body = expect_bytecode_string(args.into_iter().next().unwrap(), target)?;
                    BytecodeValue::Response(BytecodeResponseValue {
                        status: 200,
                        content_type: "application/json".to_string(),
                        body,
                        cookies: Vec::new(),
                    })
                } else if target == "Response.text" {
                    expect_bytecode_arity(target, 1, args.len())?;
                    let body = expect_bytecode_string(args.into_iter().next().unwrap(), target)?;
                    BytecodeValue::Response(BytecodeResponseValue {
                        status: 200,
                        content_type: "text/plain; charset=utf-8".to_string(),
                        body,
                        cookies: Vec::new(),
                    })
                } else if target == "Response.html" {
                    expect_bytecode_arity(target, 1, args.len())?;
                    let body = expect_bytecode_string(args.into_iter().next().unwrap(), target)?;
                    BytecodeValue::Response(BytecodeResponseValue {
                        status: 200,
                        content_type: "text/html; charset=utf-8".to_string(),
                        body,
                        cookies: Vec::new(),
                    })
                } else if target == "Response.redirect" {
                    expect_bytecode_arity(target, 1, args.len())?;
                    let target = expect_bytecode_string(args.into_iter().next().unwrap(), target)?;
                    validate_redirect_target(&target).map_err(|error| error.message)?;
                    BytecodeValue::Response(BytecodeResponseValue {
                        status: 303,
                        content_type: BYTECODE_REDIRECT_CONTENT_TYPE.to_string(),
                        body: target,
                        cookies: Vec::new(),
                    })
                } else if target == "Response.status" {
                    expect_bytecode_arity(target, 2, args.len())?;
                    let mut args = args.into_iter();
                    let status = expect_bytecode_number(args.next().unwrap(), target)?;
                    let status = u16::try_from(status)
                        .ok()
                        .filter(|status| (100..=599).contains(status))
                        .ok_or_else(|| {
                            "bytecode `Response.status` code must be 100 through 599".to_string()
                        })?;
                    let body = expect_bytecode_string(args.next().unwrap(), target)?;
                    BytecodeValue::Response(BytecodeResponseValue {
                        status,
                        content_type: "application/json".to_string(),
                        body,
                        cookies: Vec::new(),
                    })
                } else if target == "Response.file" {
                    expect_bytecode_arity(target, 2, args.len())?;
                    let mut args = args.into_iter();
                    let path = expect_bytecode_string(args.next().unwrap(), target)?;
                    let content_type = expect_bytecode_string(args.next().unwrap(), target)?;
                    require_media_path(&path).map_err(|error| error.message)?;
                    BytecodeValue::Response(BytecodeResponseValue {
                        status: 200,
                        content_type: format!("{BYTECODE_FILE_CONTENT_TYPE_PREFIX}{content_type}"),
                        body: path,
                        cookies: Vec::new(),
                    })
                } else if target == "TokenBuffer.new" {
                    expect_bytecode_arity(target, 0, args.len())?;
                    BytecodeValue::TokenBuffer(Rc::new(RefCell::new(TokenBufferValue {
                        tokens: Vec::new(),
                        cursor: 0,
                        bytes: 0,
                    })))
                } else if target == "SourceCursor.new" {
                    expect_bytecode_arity(target, 1, args.len())?;
                    let source = expect_bytecode_string(args.into_iter().next().unwrap(), target)?;
                    BytecodeValue::SourceCursor(Rc::new(RefCell::new(SourceCursorValue {
                        characters: source.chars().collect(),
                        cursor: 0,
                    })))
                } else if target == "TokenCursor.new" {
                    expect_bytecode_arity(target, 1, args.len())?;
                    let tokens = expect_bytecode_string(args.into_iter().next().unwrap(), target)?;
                    BytecodeValue::TokenCursor(Rc::new(RefCell::new(TokenCursorValue {
                        tokens: tokens.lines().map(str::to_string).collect(),
                        cursor: 0,
                    })))
                } else if target == "Tool.register" {
                    expect_bytecode_arity(target, 2, args.len())?;
                    let mut args = args.into_iter();
                    let tool_name = expect_bytecode_string(args.next().unwrap(), target)?;
                    let BytecodeValue::Function(handler) = args.next().unwrap() else {
                        return Err(
                            "bytecode `Tool.register` expected a function reference".to_string()
                        );
                    };
                    self.tools
                        .insert(tool_name.clone(), BytecodeToolHandler::Local(handler));
                    BytecodeValue::Tool(tool_name)
                } else if target == "Tool.registerRemote" {
                    expect_bytecode_arity(target, 3, args.len())?;
                    let mut args = args.into_iter();
                    let tool_name =
                        expect_bytecode_string(args.next().unwrap(), "Tool.registerRemote name")?;
                    let address = expect_bytecode_string(
                        args.next().unwrap(),
                        "Tool.registerRemote address",
                    )?;
                    let path =
                        expect_bytecode_string(args.next().unwrap(), "Tool.registerRemote path")?;
                    self.bytecode_require_allowed_outbound_address(&address)?;
                    validate_outbound_http_path(&path).map_err(|error| error.message)?;
                    self.tools.insert(
                        tool_name.clone(),
                        BytecodeToolHandler::Remote { address, path },
                    );
                    BytecodeValue::Tool(tool_name)
                } else if target == "Tool.named" {
                    expect_bytecode_arity(target, 1, args.len())?;
                    let tool_name =
                        expect_bytecode_string(args.into_iter().next().unwrap(), target)?;
                    if self.tools.contains_key(&tool_name) {
                        BytecodeValue::Tool(tool_name)
                    } else {
                        return Err(format!("unknown tool `{tool_name}`"));
                    }
                } else if target == "Tool.available" {
                    expect_bytecode_arity(target, 0, args.len())?;
                    let mut names = self.tools.keys().cloned().collect::<Vec<_>>();
                    names.sort();
                    BytecodeValue::String(names.join(","))
                } else {
                    self.call(target, args)?
                };
                stack.push(value);
            } else if let Some(send) = instruction.strip_prefix("send ") {
                let (selector, arity) = bytecode_call(send)?;
                let args = pop_bytecode_args(&mut stack, arity, instruction)?;
                let receiver = pop_bytecode_value(&mut stack, instruction)?;
                stack.push(self.send_bytecode_message(receiver, selector, args)?);
            } else if let Some(send) = instruction.strip_prefix("send_local ") {
                let (name, call) = send
                    .split_once(' ')
                    .ok_or_else(|| format!("invalid bytecode local send `{instruction}`"))?;
                let (selector, arity) = bytecode_call(call)?;
                let args = pop_bytecode_args(&mut stack, arity, instruction)?;
                let value = locals
                    .get(name)
                    .cloned()
                    .ok_or_else(|| format!("unknown bytecode local `{name}`"))?;
                let result = match value {
                    BytecodeValue::Json(json) => {
                        // Stage first: self-insertion reads a snapshot and errors leave aliases intact.
                        let mut updated = json.borrow().clone();
                        bytecode_mutate_json(&mut updated, selector, args)?;
                        *json.borrow_mut() = updated;
                        BytecodeValue::Unit
                    }
                    receiver => self.send_bytecode_message(receiver, selector, args)?,
                };
                stack.push(result);
            } else {
                return Err(format!("unsupported bytecode instruction `{instruction}`"));
            }
            pc += 1;
        }
        Ok(BytecodeValue::Unit)
    }

    fn construct_bytecode_object(
        &mut self,
        class_name: &str,
        args: Vec<BytecodeValue>,
    ) -> Result<BytecodeValue, String> {
        let class = self
            .classes
            .get(class_name)
            .cloned()
            .ok_or_else(|| format!("unknown bytecode class `{class_name}`"))?;
        let object_id = self.next_object_id;
        self.next_object_id += 1;
        self.objects.insert(
            object_id,
            BytecodeObject {
                class_name: class_name.to_string(),
                fields: class.fields,
            },
        );
        let object = BytecodeValue::Object(object_id);
        if let Some(init) = class.init {
            self.execute_function("init", init, args, Some(object.clone()))?;
        } else if !args.is_empty() {
            return Err(format!(
                "bytecode class `{class_name}` has no initializer for {} arguments",
                args.len()
            ));
        }
        Ok(object)
    }

    fn bytecode_object_field(
        &self,
        object: BytecodeValue,
        field: &str,
    ) -> Result<BytecodeValue, String> {
        let BytecodeValue::Object(id) = object else {
            return Err("load_field expected bytecode object".to_string());
        };
        self.objects
            .get(&id)
            .and_then(|object| object.fields.get(field))
            .cloned()
            .ok_or_else(|| format!("unknown bytecode field `{field}`"))
    }

    fn set_bytecode_object_field(
        &mut self,
        object: BytecodeValue,
        field: &str,
        value: BytecodeValue,
    ) -> Result<(), String> {
        let BytecodeValue::Object(id) = object else {
            return Err("store_field expected bytecode object".to_string());
        };
        let object = self
            .objects
            .get_mut(&id)
            .ok_or_else(|| format!("unknown bytecode object `{id}`"))?;
        if !object.fields.contains_key(field) {
            return Err(format!(
                "unknown bytecode field `{field}` on `{}`",
                object.class_name
            ));
        }
        object.fields.insert(field.to_string(), value);
        Ok(())
    }

    fn send_bytecode_message(
        &mut self,
        receiver: BytecodeValue,
        selector: &str,
        args: Vec<BytecodeValue>,
    ) -> Result<BytecodeValue, String> {
        if let BytecodeValue::Api(api) = receiver.clone() {
            return match selector {
                "get:use:" | "post:use:" | "put:use:" | "patch:use:" | "delete:use:" => {
                    expect_bytecode_arity(selector, 2, args.len())?;
                    let mut args = args.into_iter();
                    let path = expect_bytecode_string(args.next().unwrap(), selector)?;
                    let BytecodeValue::Function(handler) = args.next().unwrap() else {
                        return Err(format!(
                            "bytecode `Api.{selector}` expected a function handler"
                        ));
                    };
                    let method = match selector {
                        "get:use:" => "GET",
                        "post:use:" => "POST",
                        "put:use:" => "PUT",
                        "patch:use:" => "PATCH",
                        "delete:use:" => "DELETE",
                        _ => unreachable!("matched bytecode API route selector"),
                    };
                    api.borrow_mut().routes.push(BytecodeRoute {
                        method: method.to_string(),
                        path,
                        handler,
                    });
                    Ok(BytecodeValue::Unit)
                }
                "listen:" => {
                    expect_bytecode_arity(selector, 1, args.len())?;
                    let port = expect_bytecode_number(args.into_iter().next().unwrap(), selector)?;
                    if !(1..=65535).contains(&port) {
                        return Err(format!(
                            "bytecode `Api.listen:` port {port} is out of range"
                        ));
                    }
                    api.borrow_mut().listening_port = Some(port);
                    Ok(BytecodeValue::Unit)
                }
                _ => Err(format!(
                    "bytecode Api does not understand message `{selector}`"
                )),
            };
        }
        if let BytecodeValue::Request(request) = receiver.clone() {
            return match selector {
                "method" => {
                    expect_bytecode_arity(selector, 0, args.len())?;
                    Ok(BytecodeValue::String(request.method))
                }
                "path" => {
                    expect_bytecode_arity(selector, 0, args.len())?;
                    Ok(BytecodeValue::String(request.path))
                }
                "body" => {
                    expect_bytecode_arity(selector, 0, args.len())?;
                    Ok(BytecodeValue::String(request.body))
                }
                "header:" => {
                    expect_bytecode_arity(selector, 1, args.len())?;
                    let name = expect_bytecode_string(args.into_iter().next().unwrap(), selector)?;
                    Ok(BytecodeValue::String(
                        request
                            .headers
                            .get(&name.to_ascii_lowercase())
                            .cloned()
                            .unwrap_or_default(),
                    ))
                }
                "cookie:" => {
                    expect_bytecode_arity(selector, 1, args.len())?;
                    let name = expect_bytecode_string(args.into_iter().next().unwrap(), selector)?;
                    Ok(BytecodeValue::String(
                        request_cookie(&request.headers, &name).unwrap_or_default(),
                    ))
                }
                "form:" => {
                    expect_bytecode_arity(selector, 1, args.len())?;
                    let field = expect_bytecode_string(args.into_iter().next().unwrap(), selector)?;
                    Ok(BytecodeValue::String(
                        form_value(&request.body, &field).unwrap_or_default(),
                    ))
                }
                "query:" => {
                    expect_bytecode_arity(selector, 1, args.len())?;
                    let key = expect_bytecode_string(args.into_iter().next().unwrap(), selector)?;
                    Ok(BytecodeValue::String(
                        query_param(&request.path, &key).unwrap_or_default(),
                    ))
                }
                "param:" => {
                    expect_bytecode_arity(selector, 1, args.len())?;
                    let name = expect_bytecode_string(args.into_iter().next().unwrap(), selector)?;
                    Ok(BytecodeValue::String(
                        request.params.get(&name).cloned().unwrap_or_default(),
                    ))
                }
                _ => Err(format!(
                    "bytecode Request does not understand message `{selector}`"
                )),
            };
        }
        if let BytecodeValue::Response(mut response) = receiver {
            return match selector {
                "withCookie:value:" => {
                    expect_bytecode_arity(selector, 2, args.len())?;
                    let mut args = args.into_iter();
                    let name = expect_bytecode_string(args.next().unwrap(), selector)?;
                    let value = expect_bytecode_string(args.next().unwrap(), selector)?;
                    let set_cookie =
                        secure_session_cookie(&name, &value).map_err(|error| error.message)?;
                    response.cookies.push(set_cookie);
                    Ok(BytecodeValue::Response(response))
                }
                _ => Err(format!(
                    "bytecode Response does not understand message `{selector}`"
                )),
            };
        }
        if let BytecodeValue::Tool(tool_name) = receiver.clone() {
            return match selector {
                "name" => {
                    expect_bytecode_arity(selector, 0, args.len())?;
                    Ok(BytecodeValue::String(tool_name))
                }
                "invoke:" => {
                    expect_bytecode_arity(selector, 1, args.len())?;
                    let handler = self
                        .tools
                        .get(&tool_name)
                        .cloned()
                        .ok_or_else(|| format!("unknown bytecode tool `{tool_name}`"))?;
                    match handler {
                        BytecodeToolHandler::Local(handler) => self.call(&handler, args),
                        BytecodeToolHandler::Remote { address, path } => {
                            let input = expect_bytecode_string(
                                args.into_iter().next().unwrap(),
                                "Tool.invoke",
                            )?;
                            let body =
                                remote_tool_request_body(&input).map_err(|error| error.message)?;
                            let response =
                                http_post(&address, &path, "application/json", body.as_bytes())
                                    .map_err(|error| error.message)?;
                            if !(200..300).contains(&response.status) {
                                return Err(format!(
                                    "remote tool `{tool_name}` returned HTTP {}",
                                    response.status
                                ));
                            }
                            Ok(BytecodeValue::String(response.body))
                        }
                    }
                }
                _ => Err(format!(
                    "bytecode Tool does not understand message `{selector}`"
                )),
            };
        }
        if let BytecodeValue::LocalModel(model) = receiver {
            return Ok(match selector {
                "complete:" => {
                    expect_bytecode_arity(selector, 1, args.len())?;
                    let prompt =
                        expect_bytecode_string(args.into_iter().next().unwrap(), selector)?;
                    let body = ollama_generate_body(&model.model, &prompt, None, false);
                    let response = ollama_post_with_retry(
                        &model.endpoint,
                        "/api/generate",
                        body.as_bytes(),
                        self.model_retry_attempts(),
                    )
                    .map_err(|error| error.message)?;
                    if response.status != 200 {
                        return Err(format!(
                            "Ollama returned HTTP {}: {}",
                            response.status, response.body
                        ));
                    }
                    BytecodeValue::String(
                        extract_json_string_field(&response.body, "response").ok_or_else(|| {
                            "Ollama response did not include a string `response` field".to_string()
                        })?,
                    )
                }
                "completeJob:" => {
                    expect_bytecode_arity(selector, 1, args.len())?;
                    let prompt =
                        expect_bytecode_string(args.into_iter().next().unwrap(), selector)?;
                    self.enqueue_bytecode_text_job(model, prompt)?
                }
                _ => {
                    return Err(format!(
                        "bytecode LocalModel does not understand message `{selector}`"
                    ));
                }
            });
        }
        if let BytecodeValue::EmbeddingModel(model) = receiver {
            return Ok(match selector {
                "embed:" => {
                    expect_bytecode_arity(selector, 1, args.len())?;
                    let text = expect_bytecode_string(args.into_iter().next().unwrap(), selector)?;
                    let body = ollama_embedding_body(&model.model, &text);
                    let response = ollama_post_with_retry(
                        &model.endpoint,
                        "/api/embeddings",
                        body.as_bytes(),
                        self.model_retry_attempts(),
                    )
                    .map_err(|error| error.message)?;
                    if response.status != 200 {
                        return Err(format!(
                            "Ollama returned HTTP {}: {}",
                            response.status, response.body
                        ));
                    }
                    BytecodeValue::String(
                        extract_json_array_field(&response.body, "embedding").ok_or_else(|| {
                            "Ollama response did not include an `embedding` array".to_string()
                        })?,
                    )
                }
                "embedJob:" => {
                    expect_bytecode_arity(selector, 1, args.len())?;
                    let text = expect_bytecode_string(args.into_iter().next().unwrap(), selector)?;
                    self.enqueue_bytecode_embedding_job(model, text)?
                }
                _ => {
                    return Err(format!(
                        "bytecode EmbeddingModel does not understand message `{selector}`"
                    ));
                }
            });
        }
        if let BytecodeValue::Job(job) = receiver {
            return match selector {
                "id" => {
                    expect_bytecode_arity(selector, 0, args.len())?;
                    Ok(BytecodeValue::Number(job.borrow().id as i64))
                }
                "name" => {
                    expect_bytecode_arity(selector, 0, args.len())?;
                    Ok(BytecodeValue::String(job.borrow().name.clone()))
                }
                "status" => {
                    expect_bytecode_arity(selector, 0, args.len())?;
                    Ok(BytecodeValue::String(job.borrow().status.clone()))
                }
                "progress" => {
                    expect_bytecode_arity(selector, 0, args.len())?;
                    Ok(BytecodeValue::Number(job.borrow().progress))
                }
                "stage" => {
                    expect_bytecode_arity(selector, 0, args.len())?;
                    Ok(BytecodeValue::String(job.borrow().stage.clone()))
                }
                "result" => {
                    expect_bytecode_arity(selector, 0, args.len())?;
                    Ok(BytecodeValue::String(job.borrow().result.clone()))
                }
                "onComplete:" => {
                    expect_bytecode_arity(selector, 1, args.len())?;
                    let BytecodeValue::Function(handler) = args.into_iter().next().unwrap() else {
                        return Err(
                            "bytecode `Job.onComplete:` expected a function reference".to_string()
                        );
                    };
                    job.borrow_mut().on_complete = Some(handler);
                    Ok(BytecodeValue::Unit)
                }
                "finish:" => {
                    expect_bytecode_arity(selector, 1, args.len())?;
                    let result =
                        expect_bytecode_string(args.into_iter().next().unwrap(), selector)?;
                    let handler = {
                        let mut job_value = job.borrow_mut();
                        job_value.status = "complete".to_string();
                        job_value.progress = 100;
                        job_value.stage = "finished".to_string();
                        job_value.result = result;
                        job_value.on_complete.clone()
                    };
                    if let Some(handler) = handler {
                        self.call(&handler, vec![BytecodeValue::Job(job.clone())])?;
                    }
                    Ok(BytecodeValue::Unit)
                }
                _ => Err(format!(
                    "bytecode Job does not understand message `{selector}`"
                )),
            };
        }
        if let BytecodeValue::Object(id) = receiver.clone() {
            let class_name = self
                .objects
                .get(&id)
                .map(|object| object.class_name.clone())
                .ok_or_else(|| format!("unknown bytecode object `{id}`"))?;
            let method = self
                .classes
                .get(&class_name)
                .and_then(|class| class.methods.get(selector))
                .cloned()
                .ok_or_else(|| {
                    format!(
                        "bytecode class `{class_name}` does not understand message `{selector}`"
                    )
                })?;
            return self.execute_function(selector, method, args, Some(receiver));
        }
        bytecode_send(receiver, selector, args)
    }

    #[cfg_attr(not(test), allow(dead_code))]
    fn latest_api(&self) -> Result<Rc<RefCell<BytecodeApiValue>>, String> {
        self.apis
            .last()
            .cloned()
            .ok_or_else(|| "bytecode program did not create an API value".to_string())
    }

    #[cfg_attr(not(test), allow(dead_code))]
    fn invoke_api_route(
        &mut self,
        api: &Rc<RefCell<BytecodeApiValue>>,
        request: BytecodeRequestValue,
    ) -> Result<BytecodeResponseValue, String> {
        let route_path = request.path.split('?').next().unwrap_or(&request.path);
        let route = api
            .borrow()
            .routes
            .iter()
            .find(|route| route.method == request.method && route.path == route_path)
            .cloned()
            .map(|route| (route, HashMap::new()))
            .or_else(|| {
                api.borrow()
                    .routes
                    .iter()
                    .filter(|route| route.method == request.method)
                    .find_map(|route| {
                        route_params(&route.path, route_path).map(|params| (route.clone(), params))
                    })
            })
            .ok_or_else(|| {
                format!(
                    "bytecode API has no {} route for `{}`",
                    request.method, request.path
                )
            })?;
        let (route, params) = route;
        let handler_arity = self
            .functions
            .get(&route.handler)
            .map(|function| function.parameters.len())
            .ok_or_else(|| format!("unknown bytecode API handler `{}`", route.handler))?;
        let arguments = match handler_arity {
            0 => Vec::new(),
            1 => vec![BytecodeValue::Request(BytecodeRequestValue {
                params,
                ..request
            })],
            arity => {
                return Err(format!(
                    "bytecode API handler `{}` expects {arity} arguments; routes support at most one request argument",
                    route.handler
                ));
            }
        };
        match self.call(&route.handler, arguments)? {
            BytecodeValue::Response(response) => Ok(response),
            value => Err(format!(
                "bytecode API handler `{}` returned {} instead of Response",
                route.handler,
                format_bytecode_value(&value)
            )),
        }
    }
}

const BYTECODE_CAPABILITIES: [&str; 9] = [
    "cluster",
    "configuration",
    "database",
    "filesystem",
    "jobs",
    "media",
    "models",
    "server",
    "time_random",
];

struct BytecodeModuleHeader {
    body_index: usize,
    constants: Vec<BytecodeValue>,
    debug_locations: HashMap<String, BytecodeDebugLocation>,
}

fn parse_bytecode_module_header(
    lines: &[&str],
    settings: &HashMap<String, String>,
) -> Result<BytecodeModuleHeader, String> {
    let Some(first) = lines.first() else {
        return Err("bytecode has no main entry".to_string());
    };
    if *first == "oox-bytecode 1" {
        let module = lines
            .get(1)
            .and_then(|line| line.strip_prefix("module "))
            .filter(|path| !path.is_empty())
            .ok_or_else(|| "bytecode module header is missing module identity".to_string())?;
        if module.contains('\r') {
            return Err("bytecode module identity is invalid".to_string());
        }
        let mut index = 2usize;
        let mut imports = HashSet::new();
        while let Some(import) = lines
            .get(index)
            .and_then(|line| line.strip_prefix("import "))
        {
            if import.is_empty() || import.contains('\r') || !imports.insert(import) {
                return Err("bytecode module import metadata is invalid".to_string());
            }
            index += 1;
        }
        let mut capabilities = HashSet::new();
        let mut previous_capability_index = None;
        while let Some(capability) = lines
            .get(index)
            .and_then(|line| line.strip_prefix("capability "))
        {
            let capability_index = BYTECODE_CAPABILITIES
                .iter()
                .position(|known| known == &capability)
                .ok_or_else(|| "bytecode capability metadata is invalid".to_string())?;
            if !capabilities.insert(capability)
                || previous_capability_index.is_some_and(|previous| capability_index <= previous)
            {
                return Err("bytecode capability metadata is invalid".to_string());
            }
            previous_capability_index = Some(capability_index);
            index += 1;
        }
        if let Some(allowed) = settings.get("runtime.allowed_capabilities") {
            let allowed = allowed
                .split(',')
                .filter(|capability| !capability.is_empty())
                .collect::<HashSet<_>>();
            let denied = capabilities
                .iter()
                .filter(|capability| !allowed.contains(**capability))
                .copied()
                .collect::<Vec<_>>();
            if !denied.is_empty() {
                return Err(format!(
                    "bytecode requires denied capabilities: {}",
                    denied.join(",")
                ));
            }
        }
        let mut constants = Vec::new();
        while let Some(constant) = lines
            .get(index)
            .and_then(|line| line.strip_prefix("constant "))
        {
            let value =
                if let Some(value) = constant.strip_prefix("string ") {
                    BytecodeValue::String(serde_json::from_str(value).map_err(|error| {
                        format!("bytecode constant metadata is invalid: {error}")
                    })?)
                } else if let Some(value) = constant.strip_prefix("number ") {
                    BytecodeValue::Number(
                        value
                            .parse::<i64>()
                            .map_err(|_| "bytecode constant metadata is invalid".to_string())?,
                    )
                } else if let Some(value) = constant.strip_prefix("bool ") {
                    BytecodeValue::Bool(
                        value
                            .parse::<bool>()
                            .map_err(|_| "bytecode constant metadata is invalid".to_string())?,
                    )
                } else {
                    return Err("bytecode constant metadata is invalid".to_string());
                };
            constants.push(value);
            index += 1;
        }
        let mut debug_locations = HashMap::new();
        while let Some(debug) = lines
            .get(index)
            .and_then(|line| line.strip_prefix("debug "))
        {
            let mut fields = debug.splitn(3, ' ');
            let Some(function) = fields.next().filter(|value| !value.is_empty()) else {
                return Err("bytecode debug metadata is invalid".to_string());
            };
            let Some(path) = fields.next().filter(|value| !value.is_empty()) else {
                return Err("bytecode debug metadata is invalid".to_string());
            };
            let Some(line) = fields.next().and_then(|value| value.parse::<usize>().ok()) else {
                return Err("bytecode debug metadata is invalid".to_string());
            };
            if line == 0 || debug_locations.contains_key(function) {
                return Err("bytecode debug metadata is invalid".to_string());
            }
            debug_locations.insert(
                function.to_string(),
                BytecodeDebugLocation {
                    path: path.to_string(),
                    line,
                },
            );
            index += 1;
        }
        return Ok(BytecodeModuleHeader {
            body_index: index,
            constants,
            debug_locations,
        });
    }
    if first.starts_with("oox-bytecode ") {
        return Err(format!("unsupported bytecode module format `{first}`"));
    }
    Ok(BytecodeModuleHeader {
        body_index: 0,
        constants: Vec::new(),
        debug_locations: HashMap::new(),
    })
}

fn parse_bytecode_function(
    lines: &[&str],
    index: &mut usize,
    terminator: &str,
) -> Result<BytecodeFunction, String> {
    let mut parameters = Vec::new();
    let mut instructions: Vec<String> = Vec::new();
    while *index < lines.len() {
        let line = lines[*index];
        *index += 1;
        if line == terminator {
            let labels = instructions
                .iter()
                .enumerate()
                .filter_map(|(position, instruction)| {
                    instruction
                        .strip_prefix("label ")
                        .map(|label| (label.to_string(), position))
                })
                .collect();
            return Ok(BytecodeFunction {
                parameters,
                instructions,
                labels,
                debug_location: None,
            });
        }
        if let Some(name) = line.strip_prefix("param ") {
            if !instructions.is_empty() {
                return Err("bytecode parameter must appear at function start".to_string());
            }
            parameters.push(name.to_string());
        } else if !line.is_empty() {
            instructions.push(line.to_string());
        }
    }
    Err(format!("bytecode function is missing `{terminator}`"))
}

fn parse_bytecode_class(
    lines: &[&str],
    index: &mut usize,
    constants: &[BytecodeValue],
) -> Result<BytecodeClass, String> {
    let mut fields = HashMap::new();
    let mut init = None;
    let mut methods = HashMap::new();
    while *index < lines.len() {
        let line = lines[*index];
        *index += 1;
        if line == "end_class" {
            return Ok(BytecodeClass {
                fields,
                init,
                methods,
            });
        }
        if let Some(name) = line.strip_prefix("field ") {
            fields.insert(name.to_string(), BytecodeValue::Unit);
            if *index + 1 < lines.len()
                && lines[*index + 1] == format!("store_field_default {name}")
            {
                let default = parse_bytecode_literal(lines[*index], constants)?;
                fields.insert(name.to_string(), default);
                *index += 2;
            }
        } else if line == "init" {
            init = Some(parse_bytecode_function(lines, index, "end_init")?);
        } else if let Some(selector) = line.strip_prefix("msg ") {
            methods.insert(
                selector.to_string(),
                parse_bytecode_function(lines, index, "end_msg")?,
            );
        } else if line.starts_with("protocol ") || line.starts_with("requires ") {
            return Err("protocol declarations are not valid inside a class".to_string());
        }
    }
    Err("bytecode class is missing `end_class`".to_string())
}

fn parse_bytecode_literal(
    instruction: &str,
    constants: &[BytecodeValue],
) -> Result<BytecodeValue, String> {
    if let Some(index) = instruction.strip_prefix("load_const ") {
        let index = index
            .parse::<usize>()
            .map_err(|_| format!("invalid bytecode constant index `{index}`"))?;
        return constants
            .get(index)
            .cloned()
            .ok_or_else(|| format!("unknown bytecode constant `{index}`"));
    }
    if let Some(value) = instruction.strip_prefix("push_string ") {
        return serde_json::from_str::<String>(value)
            .map(BytecodeValue::String)
            .map_err(|error| format!("invalid bytecode string: {error}"));
    }
    if let Some(value) = instruction.strip_prefix("push_bool ") {
        return value
            .parse::<bool>()
            .map(BytecodeValue::Bool)
            .map_err(|_| format!("invalid bytecode Bool `{value}`"));
    }
    if let Some(value) = instruction.strip_prefix("push_number ") {
        return value
            .parse::<i64>()
            .map(BytecodeValue::Number)
            .map_err(|_| format!("invalid bytecode Number `{value}`"));
    }
    Err(format!(
        "unsupported bytecode field default `{instruction}`"
    ))
}

fn bytecode_label(labels: &HashMap<String, usize>, label: &str) -> Result<usize, String> {
    labels
        .get(label)
        .copied()
        .ok_or_else(|| format!("unknown bytecode label `{label}`"))
}

fn bytecode_call(value: &str) -> Result<(&str, usize), String> {
    let (name, arity) = value
        .rsplit_once(' ')
        .ok_or_else(|| format!("invalid bytecode call `{value}`"))?;
    Ok((
        name,
        arity
            .parse::<usize>()
            .map_err(|_| format!("invalid bytecode arity `{arity}`"))?,
    ))
}

fn pop_bytecode_value(
    stack: &mut Vec<BytecodeValue>,
    instruction: &str,
) -> Result<BytecodeValue, String> {
    stack
        .pop()
        .ok_or_else(|| format!("bytecode stack underflow at `{instruction}`"))
}

fn pop_bytecode_args(
    stack: &mut Vec<BytecodeValue>,
    arity: usize,
    instruction: &str,
) -> Result<Vec<BytecodeValue>, String> {
    if stack.len() < arity {
        return Err(format!("bytecode stack underflow at `{instruction}`"));
    }
    let args = stack.split_off(stack.len() - arity);
    Ok(args)
}

fn expect_bytecode_arity(name: &str, expected: usize, actual: usize) -> Result<(), String> {
    if expected == actual {
        Ok(())
    } else {
        Err(format!(
            "bytecode `{name}` expected {expected} arguments, got {actual}"
        ))
    }
}

fn expect_bytecode_string(value: BytecodeValue, context: &str) -> Result<String, String> {
    match value {
        BytecodeValue::String(value) => Ok(value),
        value => Err(format!(
            "bytecode `{context}` expected String, got {}",
            format_bytecode_value(&value)
        )),
    }
}

fn expect_bytecode_number(value: BytecodeValue, context: &str) -> Result<i64, String> {
    match value {
        BytecodeValue::Number(value) => Ok(value),
        _ => Err(format!("bytecode `{context}` expected Number")),
    }
}

fn bytecode_send(
    receiver: BytecodeValue,
    selector: &str,
    args: Vec<BytecodeValue>,
) -> Result<BytecodeValue, String> {
    match (receiver, selector) {
        (BytecodeValue::Database(database), "execute:parameters:") => {
            expect_bytecode_arity(selector, 2, args.len())?;
            let mut args = args.into_iter();
            let sql = expect_bytecode_string(args.next().unwrap(), selector)?;
            let parameters = expect_bytecode_string(args.next().unwrap(), selector)?;
            database_execute(&database.borrow(), &sql, &parameters)
                .map(|count| BytecodeValue::Number(count as i64))
                .map_err(|error| error.message)
        }
        (BytecodeValue::Database(database), "query:parameters:") => {
            expect_bytecode_arity(selector, 2, args.len())?;
            let mut args = args.into_iter();
            let sql = expect_bytecode_string(args.next().unwrap(), selector)?;
            let parameters = expect_bytecode_string(args.next().unwrap(), selector)?;
            database_query(&database.borrow(), &sql, &parameters)
                .map(BytecodeValue::String)
                .map_err(|error| error.message)
        }
        (BytecodeValue::Database(database), "migrate:sql:") => {
            expect_bytecode_arity(selector, 2, args.len())?;
            let mut args = args.into_iter();
            let id = expect_bytecode_string(args.next().unwrap(), selector)?;
            let sql = expect_bytecode_string(args.next().unwrap(), selector)?;
            database_migrate(&database.borrow(), &id, &sql)
                .map(BytecodeValue::Bool)
                .map_err(|error| error.message)
        }
        (BytecodeValue::Database(database), "transaction:") => {
            expect_bytecode_arity(selector, 1, args.len())?;
            let source = expect_bytecode_string(args.into_iter().next().unwrap(), selector)?;
            database_transaction(&database.borrow(), &source)
                .map(|count| BytecodeValue::Number(count as i64))
                .map_err(|error| error.message)
        }
        (BytecodeValue::Database(database), "backup:") => {
            expect_bytecode_arity(selector, 1, args.len())?;
            let name = expect_bytecode_string(args.into_iter().next().unwrap(), selector)?;
            database_backup(&database.borrow(), &name)
                .map(BytecodeValue::String)
                .map_err(|error| error.message)
        }
        (BytecodeValue::Database(database), "restore:") => {
            expect_bytecode_arity(selector, 1, args.len())?;
            let name = expect_bytecode_string(args.into_iter().next().unwrap(), selector)?;
            database_restore(&database.borrow(), &name)
                .map(BytecodeValue::Bool)
                .map_err(|error| error.message)
        }
        (BytecodeValue::Database(database), "transitionOrder:from:to:") => {
            expect_bytecode_arity(selector, 3, args.len())?;
            let mut args = args.into_iter();
            let id = expect_bytecode_string(args.next().unwrap(), selector)?;
            let from = expect_bytecode_string(args.next().unwrap(), selector)?;
            let to = expect_bytecode_string(args.next().unwrap(), selector)?;
            database_transition_order(&database.borrow(), &id, &from, &to)
                .map(BytecodeValue::Bool)
                .map_err(|error| error.message)
        }
        (BytecodeValue::Database(database), "checkoutDetails:customer:") => {
            expect_bytecode_arity(selector, 2, args.len())?;
            let mut args = args.into_iter();
            let order_id = expect_bytecode_string(args.next().unwrap(), selector)?;
            let customer_id = expect_bytecode_string(args.next().unwrap(), selector)?;
            database_checkout_details(&database.borrow(), &order_id, &customer_id)
                .map(BytecodeValue::String)
                .map_err(|error| error.message)
        }
        (BytecodeValue::Database(database), "addCartItem:customer:product:quantity:") => {
            expect_bytecode_arity(selector, 4, args.len())?;
            let mut args = args.into_iter();
            let cart_id = expect_bytecode_string(args.next().unwrap(), selector)?;
            let customer_id = expect_bytecode_string(args.next().unwrap(), selector)?;
            let product_id = expect_bytecode_string(args.next().unwrap(), selector)?;
            let quantity = expect_bytecode_number(args.next().unwrap(), selector)?;
            database_add_cart_item(
                &database.borrow(),
                &cart_id,
                &customer_id,
                &product_id,
                quantity,
            )
            .map(BytecodeValue::Bool)
            .map_err(|error| error.message)
        }
        (BytecodeValue::Database(database), "prepareCheckout:customer:order:provider:") => {
            expect_bytecode_arity(selector, 4, args.len())?;
            let mut args = args.into_iter();
            let cart_id = expect_bytecode_string(args.next().unwrap(), selector)?;
            let customer_id = expect_bytecode_string(args.next().unwrap(), selector)?;
            let order_id = expect_bytecode_string(args.next().unwrap(), selector)?;
            let provider = expect_bytecode_string(args.next().unwrap(), selector)?;
            database_prepare_checkout(
                &database.borrow(),
                &cart_id,
                &customer_id,
                &order_id,
                &provider,
            )
            .map(BytecodeValue::String)
            .map_err(|error| error.message)
        }
        (BytecodeValue::Database(database), "reserveInventory:product:quantity:expiresAt:") => {
            expect_bytecode_arity(selector, 4, args.len())?;
            let mut args = args.into_iter();
            let order_id = expect_bytecode_string(args.next().unwrap(), selector)?;
            let product_id = expect_bytecode_string(args.next().unwrap(), selector)?;
            let quantity = expect_bytecode_number(args.next().unwrap(), selector)?;
            let expires_at = expect_bytecode_number(args.next().unwrap(), selector)?;
            database_reserve_inventory(
                &database.borrow(),
                &order_id,
                &product_id,
                quantity,
                expires_at,
            )
            .map(BytecodeValue::Bool)
            .map_err(|error| error.message)
        }
        (BytecodeValue::Database(database), "releaseReservations:") => {
            expect_bytecode_arity(selector, 1, args.len())?;
            let order_id = expect_bytecode_string(args.into_iter().next().unwrap(), selector)?;
            database_release_reservations(&database.borrow(), &order_id)
                .map(|count| BytecodeValue::Number(count as i64))
                .map_err(|error| error.message)
        }
        (BytecodeValue::Database(database), "releaseExpiredReservations:") => {
            expect_bytecode_arity(selector, 1, args.len())?;
            let now = expect_bytecode_number(args.into_iter().next().unwrap(), selector)?;
            database_release_expired_reservations(&database.borrow(), now)
                .map(|count| BytecodeValue::Number(count as i64))
                .map_err(|error| error.message)
        }
        (BytecodeValue::Database(database), "consumeReservations:") => {
            expect_bytecode_arity(selector, 1, args.len())?;
            let order_id = expect_bytecode_string(args.into_iter().next().unwrap(), selector)?;
            database_consume_reservations(&database.borrow(), &order_id)
                .map(|count| BytecodeValue::Number(count as i64))
                .map_err(|error| error.message)
        }
        (
            BytecodeValue::Database(database),
            "recordPaymentEvent:provider:order:eventType:payload:",
        ) => {
            expect_bytecode_arity(selector, 5, args.len())?;
            let mut args = args.into_iter();
            let event_id = expect_bytecode_string(args.next().unwrap(), selector)?;
            let provider = expect_bytecode_string(args.next().unwrap(), selector)?;
            let order_id = expect_bytecode_string(args.next().unwrap(), selector)?;
            let event_type = expect_bytecode_string(args.next().unwrap(), selector)?;
            let payload = expect_bytecode_string(args.next().unwrap(), selector)?;
            database_record_payment_event(
                &database.borrow(),
                &event_id,
                &provider,
                &order_id,
                &event_type,
                &payload,
            )
            .map(BytecodeValue::Bool)
            .map_err(|error| error.message)
        }
        (BytecodeValue::Database(database), "finalizePayment:provider:order:event:payload:") => {
            expect_bytecode_arity(selector, 5, args.len())?;
            let mut args = args.into_iter();
            let event_id = expect_bytecode_string(args.next().unwrap(), selector)?;
            let provider = expect_bytecode_string(args.next().unwrap(), selector)?;
            let order_id = expect_bytecode_string(args.next().unwrap(), selector)?;
            let event_type = expect_bytecode_string(args.next().unwrap(), selector)?;
            let payload = expect_bytecode_string(args.next().unwrap(), selector)?;
            database_finalize_payment(
                &database.borrow(),
                &event_id,
                &provider,
                &order_id,
                &event_type,
                &payload,
            )
            .map(BytecodeValue::Bool)
            .map_err(|error| error.message)
        }
        (BytecodeValue::Database(database), "finalizeRefund:provider:order:event:payload:") => {
            expect_bytecode_arity(selector, 5, args.len())?;
            let mut args = args.into_iter();
            let event_id = expect_bytecode_string(args.next().unwrap(), selector)?;
            let provider = expect_bytecode_string(args.next().unwrap(), selector)?;
            let order_id = expect_bytecode_string(args.next().unwrap(), selector)?;
            let event_type = expect_bytecode_string(args.next().unwrap(), selector)?;
            let payload = expect_bytecode_string(args.next().unwrap(), selector)?;
            database_finalize_refund(
                &database.borrow(),
                &event_id,
                &provider,
                &order_id,
                &event_type,
                &payload,
            )
            .map(BytecodeValue::Bool)
            .map_err(|error| error.message)
        }
        (BytecodeValue::Database(database), "locator") => {
            expect_bytecode_arity(selector, 0, args.len())?;
            Ok(BytecodeValue::String(database.borrow().locator.clone()))
        }
        (BytecodeValue::Database(database), "close") => {
            expect_bytecode_arity(selector, 0, args.len())?;
            database.borrow_mut().closed = true;
            Ok(BytecodeValue::Unit)
        }
        (BytecodeValue::TokenCursor(cursor), "tokenAt:") => {
            expect_bytecode_arity(selector, 1, args.len())?;
            let offset =
                expect_bytecode_number(args.into_iter().next().unwrap(), selector)?.max(0) as usize;
            let cursor = cursor.borrow();
            Ok(BytecodeValue::String(
                cursor
                    .tokens
                    .get(cursor.cursor.saturating_add(offset))
                    .cloned()
                    .unwrap_or_default(),
            ))
        }
        (BytecodeValue::TokenCursor(cursor), "callTokensAfter:") => {
            expect_bytecode_arity(selector, 1, args.len())?;
            let offset =
                expect_bytecode_number(args.into_iter().next().unwrap(), selector)?.max(0) as usize;
            let cursor = cursor.borrow();
            Ok(BytecodeValue::String(token_cursor_call_tokens_at(
                &cursor, offset,
            )))
        }
        (BytecodeValue::TokenCursor(cursor), "peek") => {
            expect_bytecode_arity(selector, 0, args.len())?;
            let cursor = cursor.borrow();
            Ok(BytecodeValue::String(
                cursor
                    .tokens
                    .get(cursor.cursor)
                    .cloned()
                    .unwrap_or_default(),
            ))
        }
        (BytecodeValue::TokenCursor(cursor), "next") => {
            expect_bytecode_arity(selector, 0, args.len())?;
            let mut cursor = cursor.borrow_mut();
            let token = cursor
                .tokens
                .get(cursor.cursor)
                .cloned()
                .unwrap_or_default();
            if cursor.cursor < cursor.tokens.len() {
                cursor.cursor += 1;
            }
            Ok(BytecodeValue::String(token))
        }
        (BytecodeValue::TokenCursor(cursor), "isEmpty") => {
            expect_bytecode_arity(selector, 0, args.len())?;
            let cursor = cursor.borrow();
            Ok(BytecodeValue::Bool(cursor.cursor >= cursor.tokens.len()))
        }
        (BytecodeValue::TokenCursor(cursor), "remaining") => {
            expect_bytecode_arity(selector, 0, args.len())?;
            let cursor = cursor.borrow();
            Ok(BytecodeValue::String(
                cursor.tokens[cursor.cursor..].join("\n"),
            ))
        }
        (BytecodeValue::TokenCursor(cursor), "callTokens") => {
            expect_bytecode_arity(selector, 0, args.len())?;
            let cursor = cursor.borrow();
            Ok(BytecodeValue::String(token_cursor_call_tokens(&cursor)))
        }
        (BytecodeValue::SourceCursor(cursor), "peek") => {
            expect_bytecode_arity(selector, 0, args.len())?;
            let cursor = cursor.borrow();
            Ok(BytecodeValue::String(
                cursor
                    .characters
                    .get(cursor.cursor)
                    .unwrap_or(&'\0')
                    .to_string(),
            ))
        }
        (BytecodeValue::SourceCursor(cursor), "next") => {
            expect_bytecode_arity(selector, 0, args.len())?;
            let mut cursor = cursor.borrow_mut();
            let character = cursor
                .characters
                .get(cursor.cursor)
                .unwrap_or(&'\0')
                .to_string();
            if cursor.cursor < cursor.characters.len() {
                cursor.cursor += 1;
            }
            Ok(BytecodeValue::String(character))
        }
        (BytecodeValue::SourceCursor(cursor), "isEmpty") => {
            expect_bytecode_arity(selector, 0, args.len())?;
            let cursor = cursor.borrow();
            Ok(BytecodeValue::Bool(
                cursor.cursor >= cursor.characters.len(),
            ))
        }
        (BytecodeValue::TokenBuffer(buffer), "append:") => {
            expect_bytecode_arity(selector, 1, args.len())?;
            let token = expect_bytecode_string(args.into_iter().next().unwrap(), selector)?;
            append_token_buffer_token(&mut buffer.borrow_mut(), token)?;
            Ok(BytecodeValue::Unit)
        }
        (BytecodeValue::TokenBuffer(buffer), "next") => {
            expect_bytecode_arity(selector, 0, args.len())?;
            let mut buffer = buffer.borrow_mut();
            let token = buffer
                .tokens
                .get(buffer.cursor)
                .cloned()
                .unwrap_or_default();
            if buffer.cursor < buffer.tokens.len() {
                buffer.cursor += 1;
            }
            Ok(BytecodeValue::String(token))
        }
        (BytecodeValue::TokenBuffer(buffer), "reset") => {
            expect_bytecode_arity(selector, 0, args.len())?;
            buffer.borrow_mut().cursor = 0;
            Ok(BytecodeValue::Unit)
        }
        (BytecodeValue::TokenBuffer(buffer), "count") => {
            expect_bytecode_arity(selector, 0, args.len())?;
            Ok(BytecodeValue::Number(buffer.borrow().tokens.len() as i64))
        }
        (BytecodeValue::TokenBuffer(buffer), "isEmpty") => {
            expect_bytecode_arity(selector, 0, args.len())?;
            let buffer = buffer.borrow();
            Ok(BytecodeValue::Bool(buffer.cursor >= buffer.tokens.len()))
        }
        (BytecodeValue::TokenBuffer(buffer), "join") => {
            expect_bytecode_arity(selector, 0, args.len())?;
            Ok(BytecodeValue::String(buffer.borrow().tokens.join("\n")))
        }
        (BytecodeValue::TokenBuffer(buffer), "text") => {
            expect_bytecode_arity(selector, 0, args.len())?;
            Ok(BytecodeValue::String(buffer.borrow().tokens.concat()))
        }
        (BytecodeValue::Json(value), selector @ ("setString:value:" | "setNumber:value:" | "setBool:value:" | "setJson:value:" | "appendString:" | "appendNumber:" | "appendJson:")) => {
            let mut updated = value.borrow().clone();
            bytecode_mutate_json(&mut updated, selector, args)?;
            *value.borrow_mut() = updated;
            Ok(BytecodeValue::Unit)
        }
        (BytecodeValue::Json(value), "encode") => {
            expect_bytecode_arity(selector, 0, args.len())?;
            Ok(BytecodeValue::String(
                bounded_json_encode(&value.borrow()).map_err(|error| error.message)?,
            ))
        }
        (BytecodeValue::Json(value), "string:") => {
            let value = value.borrow();
            expect_bytecode_arity(selector, 1, args.len())?;
            let key = expect_bytecode_string(args.into_iter().next().unwrap(), selector)?;
            value
                .get(&key)
                .and_then(JsonValue::as_str)
                .map(|field| BytecodeValue::String(field.to_string()))
                .ok_or_else(|| format!("bytecode Json field `{key}` must be a String"))
        }
        (BytecodeValue::Json(value), "number:") => {
            let value = value.borrow();
            expect_bytecode_arity(selector, 1, args.len())?;
            let key = expect_bytecode_string(args.into_iter().next().unwrap(), selector)?;
            value
                .get(&key)
                .and_then(JsonValue::as_i64)
                .map(BytecodeValue::Number)
                .ok_or_else(|| format!("bytecode Json field `{key}` must be a Number"))
        }
        (BytecodeValue::Json(value), "bool:") => {
            let value = value.borrow();
            expect_bytecode_arity(selector, 1, args.len())?;
            let key = expect_bytecode_string(args.into_iter().next().unwrap(), selector)?;
            value
                .get(&key)
                .and_then(JsonValue::as_bool)
                .map(BytecodeValue::Bool)
                .ok_or_else(|| format!("bytecode Json field `{key}` must be a Bool"))
        }
        (BytecodeValue::Json(value), "object:") => {
            let value = value.borrow();
            expect_bytecode_arity(selector, 1, args.len())?;
            let key = expect_bytecode_string(args.into_iter().next().unwrap(), selector)?;
            value
                .get(&key)
                .filter(|field| field.is_object())
                .cloned()
                .map(|field| BytecodeValue::Json(Rc::new(RefCell::new(field))))
                .ok_or_else(|| format!("bytecode Json field `{key}` must be an object"))
        }
        (BytecodeValue::Json(value), "array:") => {
            let value = value.borrow();
            expect_bytecode_arity(selector, 1, args.len())?;
            let key = expect_bytecode_string(args.into_iter().next().unwrap(), selector)?;
            value
                .get(&key)
                .filter(|field| field.is_array())
                .map(|field| {
                    bounded_json_encode(field)
                        .map(BytecodeValue::String)
                        .map_err(|error| error.message)
                })
                .transpose()?
                .ok_or_else(|| format!("bytecode Json field `{key}` must be an array"))
        }
        (BytecodeValue::Result { value, .. }, "isOk") => {
            expect_bytecode_arity(selector, 0, args.len())?;
            Ok(BytecodeValue::Bool(value.is_some()))
        }
        (BytecodeValue::Result { error, .. }, "isErr") => {
            expect_bytecode_arity(selector, 0, args.len())?;
            Ok(BytecodeValue::Bool(error.is_some()))
        }
        (
            BytecodeValue::Result {
                value: Some(value), ..
            },
            "valueOr:",
        ) => {
            expect_bytecode_arity(selector, 1, args.len())?;
            Ok(*value)
        }
        (BytecodeValue::Result { value: None, .. }, "valueOr:") => {
            expect_bytecode_arity(selector, 1, args.len())?;
            Ok(args.into_iter().next().unwrap())
        }
        (
            BytecodeValue::Result {
                error: Some(error), ..
            },
            "errorOr:",
        ) => {
            expect_bytecode_arity(selector, 1, args.len())?;
            Ok(*error)
        }
        (BytecodeValue::Result { error: None, .. }, "errorOr:") => {
            expect_bytecode_arity(selector, 1, args.len())?;
            Ok(args.into_iter().next().unwrap())
        }
        (_, selector) => Err(format!("unsupported bytecode selector `{selector}`")),
    }
}

fn bytecode_mutate_json(
    value: &mut JsonValue,
    selector: &str,
    args: Vec<BytecodeValue>,
) -> Result<(), String> {
    match selector {
        "setString:value:" | "setNumber:value:" | "setBool:value:" | "setJson:value:" => {
            expect_bytecode_arity(selector, 2, args.len())?;
            let mut args = args.into_iter();
            let key = expect_bytecode_string(args.next().unwrap(), selector)?;
            let field = args.next().unwrap();
            let field = match selector {
                "setString:value:" => JsonValue::String(expect_bytecode_string(field, selector)?),
                "setNumber:value:" => JsonValue::from(expect_bytecode_number(field, selector)?),
                "setBool:value:" => match field {
                    BytecodeValue::Bool(value) => JsonValue::Bool(value),
                    _ => return Err(format!("bytecode `{selector}` expected Bool")),
                },
                "setJson:value:" => bytecode_json_value(field, selector)?,
                _ => unreachable!(),
            };
            let object = value
                .as_object_mut()
                .ok_or_else(|| format!("bytecode `{selector}` requires a Json object"))?;
            object.insert(key, field);
            Ok(())
        }
        "appendString:" | "appendNumber:" | "appendJson:" => {
            expect_bytecode_arity(selector, 1, args.len())?;
            let field = args.into_iter().next().unwrap();
            let field = match selector {
                "appendString:" => JsonValue::String(expect_bytecode_string(field, selector)?),
                "appendNumber:" => JsonValue::from(expect_bytecode_number(field, selector)?),
                "appendJson:" => bytecode_json_value(field, selector)?,
                _ => unreachable!(),
            };
            let array = value
                .as_array_mut()
                .ok_or_else(|| format!("bytecode `{selector}` requires a Json array"))?;
            array.push(field);
            Ok(())
        }
        _ => Err(format!("unsupported bytecode Json selector `{selector}`")),
    }
}

fn bytecode_json_value(value: BytecodeValue, selector: &str) -> Result<JsonValue, String> {
    match value {
        BytecodeValue::Json(value) => Ok(value.borrow().clone()),
        _ => Err(format!("bytecode `{selector}` expected Json")),
    }
}

fn format_bytecode_value(value: &BytecodeValue) -> String {
    match value {
        BytecodeValue::Unit => "()".to_string(),
        BytecodeValue::Bool(value) => value.to_string(),
        BytecodeValue::Number(value) => value.to_string(),
        BytecodeValue::String(value) => value.clone(),
        BytecodeValue::Json(value) => value.borrow().to_string(),
        BytecodeValue::Api(api) => format!("<Api {} routes>", api.borrow().routes.len()),
        BytecodeValue::Request(request) => {
            format!("<Request {} {}>", request.method, request.path)
        }
        BytecodeValue::Response(response) => response.body.clone(),
        BytecodeValue::TokenBuffer(buffer) => {
            format!("<TokenBuffer {}>", buffer.borrow().tokens.len())
        }
        BytecodeValue::SourceCursor(cursor) => format!("<SourceCursor {}>", cursor.borrow().cursor),
        BytecodeValue::TokenCursor(cursor) => format!("<TokenCursor {}>", cursor.borrow().cursor),
        BytecodeValue::Database(database) => {
            format!("<Database {}>", database.borrow().locator)
        }
        BytecodeValue::Job(job) => format!("<Job #{}>", job.borrow().id),
        BytecodeValue::LocalModel(model) => format!("<LocalModel {}>", model.model),
        BytecodeValue::EmbeddingModel(model) => {
            format!("<EmbeddingModel {}>", model.model)
        }
        BytecodeValue::Function(name) => format!("<Function {name}>"),
        BytecodeValue::Tool(name) => format!("<Tool {name}>"),
        BytecodeValue::Object(id) => format!("<Object #{id}>"),
        BytecodeValue::Result { value: Some(_), .. } => "<Result.ok>".to_string(),
        BytecodeValue::Result { .. } => "<Result.err>".to_string(),
    }
}

pub fn compiler_symbol_index_for_host(path: &str) -> Result<String, String> {
    let body =
        fs::read_to_string(path).map_err(|error| format!("failed to read `{path}`: {error}"))?;
    let package =
        extract_json_string_field(&body, "package").unwrap_or_else(|| "unknown".to_string());
    let source_count = extract_json_number_field(&body, "sourceCount").unwrap_or(0);
    let symbol_count = extract_json_number_field(&body, "symbolCount").unwrap_or(0);
    Ok(format!(
        "symbols package={package} sources={source_count} count={symbol_count}"
    ))
}

fn diagnostic(path: &str, line: usize, column: usize, stage: &str, message: &str) -> String {
    format!("{path}:{line}:{column}: {stage} error: {message}")
}

fn typecheck_location(source: &str, message: &str) -> Option<(usize, usize)> {
    let symbol = diagnostic_symbol(message)?;
    find_source_location(source, symbol)
}

fn diagnostic_symbol(message: &str) -> Option<&str> {
    let start = message.find('`')? + 1;
    let rest = &message[start..];
    let end = rest.find('`')?;
    Some(&rest[..end])
}

fn find_source_location(source: &str, needle: &str) -> Option<(usize, usize)> {
    for (line_index, line) in source.lines().enumerate() {
        if let Some(column_index) = line.find(needle) {
            return Some((line_index + 1, column_index + 1));
        }
    }
    None
}

fn parse_source_for_compiler(source: &str) -> Result<Program, String> {
    let mut parser = Parser::new(source)
        .map_err(|error| format!("{}:{}: {}", error.line, error.column, error.message))?;
    parser
        .parse_program()
        .map_err(|error| format!("{}:{}: {}", error.line, error.column, error.message))
}

fn compiler_lex_summary(source: &str) -> Result<String, RuntimeError> {
    let tokens = lex(source).map_err(|error| {
        RuntimeError::new(format!(
            "{}:{}: {}",
            error.line, error.column, error.message
        ))
    })?;
    let mut names = Vec::new();

    for token in tokens {
        match token.kind {
            TokenKind::Eof => {}
            kind => names.push(token_kind_name(&kind).to_string()),
        }
    }

    Ok(names.join(" "))
}

fn compiler_lower_summary(tokens: &str) -> String {
    let function_count = tokens
        .split_whitespace()
        .filter(|token| *token == "fn")
        .count();
    let class_count = tokens
        .split_whitespace()
        .filter(|token| *token == "class")
        .count();
    let protocol_count = tokens
        .split_whitespace()
        .filter(|token| *token == "protocol")
        .count();

    format!("oox-ir functions={function_count} classes={class_count} protocols={protocol_count}")
}

fn compiler_ast_summary(program: &Program) -> String {
    let mut function_count = 0;
    let mut class_count = 0;
    let mut protocol_count = 0;
    let mut field_count = 0;
    let mut message_count = 0;
    let mut requirement_count = 0;

    for item in &program.items {
        match item {
            Item::Import(_) => {}
            Item::Function(_) => function_count += 1,
            Item::Class(class) => {
                class_count += 1;
                for member in &class.members {
                    match member {
                        ClassMember::Field(_) => field_count += 1,
                        ClassMember::Init(_) | ClassMember::Message(_) => message_count += 1,
                    }
                }
            }
            Item::Protocol(protocol) => {
                protocol_count += 1;
                requirement_count += protocol.requirements.len();
            }
        }
    }

    format!(
        "ast functions={function_count} classes={class_count} protocols={protocol_count} fields={field_count} messages={message_count} requirements={requirement_count}"
    )
}

fn compiler_bytecode_summary(program: &Program) -> String {
    let mut ops = 0;
    let mut entry = "none";
    let mut lines = Vec::new();
    let mut next_label = 0;
    let function_names = program
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Function(function) => Some(function.name.as_str()),
            _ => None,
        })
        .collect::<HashSet<_>>();
    let class_names = program.items.iter().filter_map(|item| match item {
        Item::Class(class) => Some(class.name.as_str()),
        _ => None,
    }).collect::<HashSet<_>>();

    for item in &program.items {
        match item {
            Item::Import(_) => {}
            Item::Function(function) => {
                ops += 1 + count_block_ops(&function.body);
                if function.name == "main" {
                    entry = "main";
                }
                lines.push(format!("fn {}", function.name));
                for parameter in &function.params {
                    lines.push(format!("param {}", parameter.name));
                }
                let mut available_classes = class_names.clone();
                for param in &function.params { available_classes.remove(param.name.as_str()); }
                emit_block_bytecode(&function.body, &mut lines, &mut next_label, &function_names, &mut available_classes);
                lines.push("end".to_string());
            }
            Item::Class(class) => {
                ops += 1;
                lines.push(format!("class {}", class.name));
                for member in &class.members {
                    match member {
                        ClassMember::Field(field) => {
                            ops += 1;
                            lines.push(format!("field {}", field.name));
                            if let Some(default) = &field.default {
                                ops += count_expr_ops(default);
                                emit_expr_bytecode(default, &mut lines, &function_names, &class_names);
                                lines.push(format!("store_field_default {}", field.name));
                            }
                        }
                        ClassMember::Init(init) => {
                            ops += 1 + count_block_ops(&init.body);
                            lines.push("init".to_string());
                            for parameter in &init.params {
                                lines.push(format!("param {}", parameter.name));
                            }
                            let mut available_classes = class_names.clone();
                            for param in &init.params { available_classes.remove(param.name.as_str()); }
                            emit_block_bytecode(
                                &init.body,
                                &mut lines,
                                &mut next_label,
                                &function_names,
                                &mut available_classes,
                            );
                            lines.push("end_init".to_string());
                        }
                        ClassMember::Message(method) => {
                            ops += 1 + count_block_ops(&method.body);
                            lines.push(format!("msg {}", method_selector_name(&method.selector)));
                            for piece in &method.selector.pieces {
                                if let Some(parameter) = &piece.parameter {
                                    lines.push(format!("param {}", parameter.name));
                                }
                            }
                            let mut available_classes = class_names.clone();
                            for piece in &method.selector.pieces {
                                if let Some(param) = &piece.parameter { available_classes.remove(param.name.as_str()); }
                            }
                            emit_block_bytecode(
                                &method.body,
                                &mut lines,
                                &mut next_label,
                                &function_names,
                                &mut available_classes,
                            );
                            lines.push("end_msg".to_string());
                        }
                    }
                }
                lines.push("end_class".to_string());
            }
            Item::Protocol(protocol) => {
                ops += 1 + protocol.requirements.len();
                lines.push(format!("protocol {}", protocol.name));
                for requirement in &protocol.requirements {
                    match requirement {
                        ProtocolRequirement::Message(selector) => {
                            lines.push(format!("requires {}", method_selector_name(selector)));
                        }
                    }
                }
                lines.push("end_protocol".to_string());
            }
        }
    }

    let mut output = vec![format!("bytecode ops={ops}"), format!("entry {entry}")];
    output.extend(lines);
    output.join("\n")
}

fn count_block_ops(block: &Block) -> usize {
    block.statements.iter().map(count_stmt_ops).sum()
}

fn count_stmt_ops(statement: &Stmt) -> usize {
    match statement {
        Stmt::Let { value, .. } => 1 + count_expr_ops(value),
        Stmt::TryLet { value, .. } => 2 + count_expr_ops(value),
        Stmt::Assign { target, value } => 1 + count_expr_ops(target) + count_expr_ops(value),
        Stmt::Return(value) => 1 + value.as_ref().map(count_expr_ops).unwrap_or(0),
        Stmt::Expr(expr) => 1 + count_expr_ops(expr),
        Stmt::If {
            condition,
            then_block,
            else_block,
        } => {
            1 + count_expr_ops(condition)
                + count_block_ops(then_block)
                + else_block.as_ref().map(count_block_ops).unwrap_or(0)
        }
        Stmt::While { condition, body } => 1 + count_expr_ops(condition) + count_block_ops(body),
    }
}

fn count_expr_ops(expr: &Expr) -> usize {
    match expr {
        Expr::Ident(_) | Expr::String(_) | Expr::Bool(_) | Expr::Number(_) => 1,
        Expr::Member { base, .. } => 1 + count_expr_ops(base),
        Expr::Call { callee, args } => {
            1 + count_expr_ops(callee) + args.iter().map(count_expr_ops).sum::<usize>()
        }
        Expr::KeywordConstruct { selector, .. } => 1 + count_selector_argument_ops(selector),
        Expr::MessageSend { receiver, selector } => {
            1 + count_expr_ops(receiver) + count_selector_argument_ops(selector)
        }
    }
}

fn count_selector_argument_ops(selector: &Selector) -> usize {
    selector
        .pieces
        .iter()
        .filter_map(|piece| piece.argument.as_ref())
        .map(count_expr_ops)
        .sum()
}

fn emit_block_bytecode(
    block: &Block,
    lines: &mut Vec<String>,
    next_label: &mut usize,
    function_names: &HashSet<&str>,
    class_names: &mut HashSet<&str>,
) {
    for statement in &block.statements {
        emit_stmt_bytecode(statement, lines, next_label, function_names, class_names);
    }
}

fn emit_stmt_bytecode(
    statement: &Stmt,
    lines: &mut Vec<String>,
    next_label: &mut usize,
    function_names: &HashSet<&str>,
    class_names: &mut HashSet<&str>,
) {
    match statement {
        Stmt::Let { name, value } => {
            emit_expr_bytecode(value, lines, function_names, class_names);
            lines.push(format!("store_local {name}"));
            class_names.remove(name.as_str());
        }
        Stmt::TryLet { name, value } => {
            emit_expr_bytecode(value, lines, function_names, class_names);
            lines.push("try_unwrap_or_return".to_string());
            lines.push(format!("store_local {name}"));
            class_names.remove(name.as_str());
        }
        Stmt::Assign { target, value } => {
            emit_expr_bytecode(value, lines, function_names, class_names);
            emit_assign_target_bytecode(target, lines, function_names, class_names);
        }
        Stmt::Return(value) => {
            if let Some(value) = value {
                emit_expr_bytecode(value, lines, function_names, class_names);
                lines.push("return_value".to_string());
            } else {
                lines.push("return_unit".to_string());
            }
        }
        Stmt::Expr(expr) => {
            emit_expr_bytecode(expr, lines, function_names, class_names);
            lines.push("pop".to_string());
        }
        Stmt::If {
            condition,
            then_block,
            else_block,
        } => {
            let label = *next_label;
            *next_label += 1;
            emit_expr_bytecode(condition, lines, function_names, class_names);
            match else_block {
                Some(else_block) => {
                    lines.push(format!("jump_if_false else_if_{label}"));
                    emit_block_bytecode(then_block, lines, next_label, function_names, &mut class_names.clone());
                    lines.push(format!("jump end_if_{label}"));
                    lines.push(format!("label else_if_{label}"));
                    emit_block_bytecode(else_block, lines, next_label, function_names, &mut class_names.clone());
                    lines.push(format!("label end_if_{label}"));
                }
                None => {
                    lines.push(format!("jump_if_false end_if_{label}"));
                    emit_block_bytecode(then_block, lines, next_label, function_names, &mut class_names.clone());
                    lines.push(format!("label end_if_{label}"));
                }
            }
        }
        Stmt::While { condition, body } => {
            let label = *next_label;
            *next_label += 1;
            lines.push(format!("label while_{label}"));
            emit_expr_bytecode(condition, lines, function_names, class_names);
            lines.push(format!("jump_if_false end_while_{label}"));
            emit_block_bytecode(body, lines, next_label, function_names, &mut class_names.clone());
            lines.push(format!("jump while_{label}"));
            lines.push(format!("label end_while_{label}"));
        }
    }
}

fn emit_expr_bytecode(expr: &Expr, lines: &mut Vec<String>, function_names: &HashSet<&str>, class_names: &HashSet<&str>) {
    match expr {
        Expr::Ident(name) if function_names.contains(name.as_str()) => {
            lines.push(format!("push_function {name}"))
        }
        Expr::Ident(name) if class_names.contains(name.as_str()) => lines.push(format!("construct {name} 0")),
        Expr::Ident(name) => lines.push(format!("load_local {name}")),
        Expr::Member { base, field } => {
            emit_expr_bytecode(base, lines, function_names, class_names);
            lines.push(format!("load_field {field}"));
        }
        Expr::String(value) => lines.push(format!("push_string {}", serde_json::to_string(value).expect("String JSON serialization cannot fail"))),
        Expr::Bool(value) => lines.push(format!("push_bool {value}")),
        Expr::Number(value) => lines.push(format!("push_number {value}")),
        Expr::Call { callee, args } => {
            for arg in args {
                emit_expr_bytecode(arg, lines, function_names, class_names);
            }
            lines.push(format!("call {} {}", callable_name(callee), args.len()));
        }
        Expr::KeywordConstruct { callee, selector } => {
            for piece in &selector.pieces {
                if let Some(argument) = &piece.argument {
                    emit_expr_bytecode(argument, lines, function_names, class_names);
                }
            }
            lines.push(format!(
                "construct {} {}",
                callee,
                selector_argument_count(selector)
            ));
        }
        Expr::MessageSend { receiver, selector } => {
            let name = selector_name(selector);
            let arity = selector_argument_count(selector);
            if let Expr::Ident(local) = receiver.as_ref() {
                if is_mutating_json_selector(&name) {
                    for piece in &selector.pieces {
                        if let Some(argument) = &piece.argument {
                            emit_expr_bytecode(argument, lines, function_names, class_names);
                        }
                    }
                    lines.push(format!("send_local {local} {name} {arity}"));
                    return;
                }
            }
            emit_expr_bytecode(receiver, lines, function_names, class_names);
            for piece in &selector.pieces {
                if let Some(argument) = &piece.argument {
                    emit_expr_bytecode(argument, lines, function_names, class_names);
                }
            }
            lines.push(format!("send {name} {arity}"));
        }
    }
}

fn is_mutating_json_selector(selector: &str) -> bool {
    matches!(
        selector,
        "setString:value:"
            | "setNumber:value:"
            | "setBool:value:"
            | "setJson:value:"
            | "appendString:"
            | "appendNumber:"
            | "appendJson:"
    )
}

fn emit_assign_target_bytecode(
    target: &Expr,
    lines: &mut Vec<String>,
    function_names: &HashSet<&str>,
    class_names: &HashSet<&str>,
) {
    match target {
        Expr::Ident(name) => lines.push(format!("store_local {name}")),
        Expr::Member { base, field } => {
            emit_expr_bytecode(base, lines, function_names, class_names);
            lines.push(format!("store_field {field}"));
        }
        _ => lines.push("store_invalid".to_string()),
    }
}

fn selector_argument_count(selector: &Selector) -> usize {
    selector
        .pieces
        .iter()
        .filter(|piece| piece.argument.is_some())
        .count()
}

fn typecheck_program(program: &Program) -> Result<String, RuntimeError> {
    let mut symbols = HashSet::new();
    let known_types = collect_known_types(program)?;
    let protocols = collect_protocols(program);
    let functions = collect_function_signatures(program);
    let classes = collect_class_signatures(program);
    let mut function_count = 0;
    let mut class_count = 0;
    let mut protocol_count = 0;

    for item in &program.items {
        match item {
            Item::Import(_) => {}
            Item::Function(function) => {
                function_count += 1;
                insert_unique(&mut symbols, &function.name, "top-level symbol")?;
                typecheck_function(function, &known_types, &functions, &classes)?;
                ownership_check_function(function, &functions, &classes)?;
            }
            Item::Class(class) => {
                class_count += 1;
                insert_unique(&mut symbols, &class.name, "top-level symbol")?;
                typecheck_class(class, &known_types, &protocols, &functions, &classes)?;
                ownership_check_class(class, &functions, &classes)?;
            }
            Item::Protocol(protocol) => {
                protocol_count += 1;
                insert_unique(&mut symbols, &protocol.name, "top-level symbol")?;
                typecheck_protocol(protocol, &known_types)?;
            }
        }
    }

    Ok(format!(
        "type-ok functions={function_count} classes={class_count} protocols={protocol_count}"
    ))
}

#[derive(Debug, Clone)]
struct FunctionSignature {
    params: Vec<TypeSignature>,
    return_type: String,
}

#[derive(Debug, Clone)]
struct TypeSignature {
    name: String,
    immutable_borrow: bool,
    mutable_borrow: bool,
}

impl TypeSignature {
    fn from(type_ref: &TypeRef) -> Self {
        Self {
            name: type_ref_name(type_ref),
            immutable_borrow: type_ref.immutable_borrow,
            mutable_borrow: type_ref.mutable_borrow,
        }
    }

    fn owned(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            immutable_borrow: false,
            mutable_borrow: false,
        }
    }

    fn borrowed(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            immutable_borrow: true,
            mutable_borrow: false,
        }
    }
}

#[derive(Debug, Clone)]
struct ClassSignature {
    fields: HashMap<String, String>,
    init_params: Vec<TypeSignature>,
    messages: HashMap<String, FunctionSignature>,
}

fn collect_function_signatures(program: &Program) -> HashMap<&str, FunctionSignature> {
    let mut functions = HashMap::new();
    for item in &program.items {
        if let Item::Function(function) = item {
            functions.insert(
                function.name.as_str(),
                FunctionSignature {
                    params: function
                        .params
                        .iter()
                        .map(|param| TypeSignature::from(&param.ty))
                        .collect(),
                    return_type: function
                        .return_type
                        .as_ref()
                        .map(type_ref_name)
                        .unwrap_or_else(|| "Unit".to_string()),
                },
            );
        }
    }
    functions
}

fn collect_class_signatures(program: &Program) -> HashMap<&str, ClassSignature> {
    let mut classes = HashMap::new();
    for item in &program.items {
        let Item::Class(class) = item else {
            continue;
        };

        let mut fields = HashMap::new();
        let mut init_params = Vec::new();
        let mut messages = HashMap::new();
        for member in &class.members {
            match member {
                ClassMember::Field(field) => {
                    fields.insert(field.name.clone(), type_ref_name(&field.ty));
                }
                ClassMember::Init(init) => {
                    init_params = init
                        .params
                        .iter()
                        .map(|param| TypeSignature::from(&param.ty))
                        .collect();
                }
                ClassMember::Message(method) => {
                    messages.insert(
                        method_selector_name(&method.selector),
                        FunctionSignature {
                            params: method
                                .selector
                                .pieces
                                .iter()
                                .filter_map(|piece| piece.parameter.as_ref())
                                .map(|param| TypeSignature::from(&param.ty))
                                .collect(),
                            return_type: method
                                .return_type
                                .as_ref()
                                .map(type_ref_name)
                                .unwrap_or_else(|| "Unit".to_string()),
                        },
                    );
                }
            }
        }

        classes.insert(
            class.name.as_str(),
            ClassSignature {
                fields,
                init_params,
                messages,
            },
        );
    }
    classes
}

fn collect_protocols<'a>(program: &'a Program) -> HashMap<&'a str, &'a Protocol> {
    let mut protocols = HashMap::new();
    for item in &program.items {
        if let Item::Protocol(protocol) = item {
            protocols.insert(protocol.name.as_str(), protocol);
        }
    }
    protocols
}

fn collect_known_types(program: &Program) -> Result<HashSet<String>, RuntimeError> {
    let mut known = [
        "String",
        "Bool",
        "Int",
        "Number",
        "Unit",
        "Object",
        "Function",
        "Config",
        "Api",
        "Request",
        "Response",
        "Json",
        "TokenBuffer",
        "SourceCursor",
        "TokenCursor",
        "Job",
        "LocalModel",
        "EmbeddingModel",
        "ImageModel",
        "Tool",
        "Peer",
        "Result",
        "Error",
        "IOError",
        "Never",
    ]
    .into_iter()
    .map(str::to_string)
    .collect::<HashSet<_>>();

    for item in &program.items {
        match item {
            Item::Import(_) => {}
            Item::Function(_) => {}
            Item::Class(class) => {
                known.insert(class.name.clone());
            }
            Item::Protocol(protocol) => {
                known.insert(protocol.name.clone());
            }
        }
    }

    Ok(known)
}

fn typecheck_function(
    function: &Function,
    known_types: &HashSet<String>,
    functions: &HashMap<&str, FunctionSignature>,
    classes: &HashMap<&str, ClassSignature>,
) -> Result<(), RuntimeError> {
    let mut params = HashSet::new();
    let mut scope = HashMap::new();
    for param in &function.params {
        insert_unique(&mut params, &param.name, "function parameter")?;
        typecheck_type_ref(&param.ty, known_types)?;
        scope.insert(param.name.clone(), type_ref_name(&param.ty));
    }
    if let Some(return_type) = &function.return_type {
        typecheck_type_ref(return_type, known_types)?;
    }
    let return_type = function
        .return_type
        .as_ref()
        .map(type_ref_name)
        .unwrap_or_else(|| "Unit".to_string());
    typecheck_block(&function.body, &mut scope, &return_type, functions, classes)?;
    Ok(())
}

fn typecheck_class(
    class: &Class,
    known_types: &HashSet<String>,
    protocols: &HashMap<&str, &Protocol>,
    functions: &HashMap<&str, FunctionSignature>,
    classes: &HashMap<&str, ClassSignature>,
) -> Result<(), RuntimeError> {
    let mut fields = HashSet::new();
    let mut messages = HashSet::new();
    let mut init_count = 0;

    for member in &class.members {
        match member {
            ClassMember::Field(field) => {
                insert_unique(&mut fields, &field.name, "field")?;
                typecheck_type_ref(&field.ty, known_types)?;
            }
            ClassMember::Init(init) => {
                init_count += 1;
                if init_count > 1 {
                    return Err(RuntimeError::new(format!(
                        "class `{}` defines more than one initializer",
                        class.name
                    )));
                }
                let mut params = HashSet::new();
                let mut scope = HashMap::from([("self".to_string(), class.name.clone())]);
                for param in &init.params {
                    insert_unique(&mut params, &param.name, "initializer parameter")?;
                    typecheck_type_ref(&param.ty, known_types)?;
                    scope.insert(param.name.clone(), type_ref_name(&param.ty));
                }
                typecheck_block(&init.body, &mut scope, "Unit", functions, classes)?;
            }
            ClassMember::Message(method) => {
                insert_unique(
                    &mut messages,
                    &method_selector_name(&method.selector),
                    "message",
                )?;
                typecheck_method_selector(&method.selector, known_types)?;
                if let Some(return_type) = &method.return_type {
                    typecheck_type_ref(return_type, known_types)?;
                }
                let mut scope = HashMap::from([("self".to_string(), class.name.clone())]);
                for piece in &method.selector.pieces {
                    if let Some(param) = &piece.parameter {
                        scope.insert(param.name.clone(), type_ref_name(&param.ty));
                    }
                }
                let return_type = method
                    .return_type
                    .as_ref()
                    .map(type_ref_name)
                    .unwrap_or_else(|| "Unit".to_string());
                typecheck_block(&method.body, &mut scope, &return_type, functions, classes)?;
            }
        }
    }

    for protocol_name in &class.conforms_to {
        let Some(protocol) = protocols.get(protocol_name.as_str()) else {
            return Err(RuntimeError::new(format!(
                "class `{}` conforms to unknown protocol `{}`",
                class.name, protocol_name
            )));
        };
        for requirement in &protocol.requirements {
            match requirement {
                ProtocolRequirement::Message(selector) => {
                    let selector_name = method_selector_name(selector);
                    let implementation = class.members.iter().find_map(|member| match member {
                        ClassMember::Message(method)
                            if method_selector_name(&method.selector) == selector_name =>
                        {
                            Some(&method.selector)
                        }
                        _ => None,
                    });
                    let Some(implementation) = implementation else {
                        return Err(RuntimeError::new(format!(
                            "class `{}` does not implement protocol `{}` requirement `{}`",
                            class.name, protocol_name, selector_name
                        )));
                    };
                    if !method_selector_conforms(implementation, selector) {
                        return Err(RuntimeError::new(format!(
                            "class `{}` message `{}` does not match protocol `{}` requirement signature",
                            class.name, selector_name, protocol_name
                        )));
                    }
                }
            }
        }
    }

    Ok(())
}

fn typecheck_block(
    block: &Block,
    scope: &mut HashMap<String, String>,
    return_type: &str,
    functions: &HashMap<&str, FunctionSignature>,
    classes: &HashMap<&str, ClassSignature>,
) -> Result<(), RuntimeError> {
    for statement in &block.statements {
        typecheck_stmt(statement, scope, return_type, functions, classes)?;
    }
    Ok(())
}

fn typecheck_stmt(
    statement: &Stmt,
    scope: &mut HashMap<String, String>,
    return_type: &str,
    functions: &HashMap<&str, FunctionSignature>,
    classes: &HashMap<&str, ClassSignature>,
) -> Result<(), RuntimeError> {
    match statement {
        Stmt::Let { name, value } => {
            let value_type = infer_expr_type(value, scope, functions, classes)?;
            scope.insert(name.clone(), value_type);
        }
        Stmt::TryLet { name, value } => {
            let value_type = infer_expr_type(value, scope, functions, classes)?;
            let Some((ok_type, error_type)) = result_type_args(&value_type) else {
                return Err(RuntimeError::new(format!(
                    "try expects `Result<T, E>`, got `{value_type}`"
                )));
            };
            require_assignable(return_type, &format!("Result<Never, {error_type}>"))?;
            scope.insert(name.clone(), ok_type.to_string());
        }
        Stmt::Assign { target, value } => {
            let value_type = infer_expr_type(value, scope, functions, classes)?;
            let target_type = infer_assignment_target_type(target, scope, classes)?;
            require_assignable(&target_type, &value_type)?;
        }
        Stmt::Return(value) => {
            let value_type = match value {
                Some(value) => infer_expr_type(value, scope, functions, classes)?,
                None => "Unit".to_string(),
            };
            require_assignable(return_type, &value_type)?;
        }
        Stmt::Expr(expr) => {
            infer_expr_type(expr, scope, functions, classes)?;
        }
        Stmt::If {
            condition,
            then_block,
            else_block,
        } => {
            let condition_type = infer_expr_type(condition, scope, functions, classes)?;
            require_assignable("Bool", &condition_type)?;
            let mut nested = scope.clone();
            typecheck_block(then_block, &mut nested, return_type, functions, classes)?;
            if let Some(else_block) = else_block {
                let mut nested = scope.clone();
                typecheck_block(else_block, &mut nested, return_type, functions, classes)?;
            }
        }
        Stmt::While { condition, body } => {
            let condition_type = infer_expr_type(condition, scope, functions, classes)?;
            require_assignable("Bool", &condition_type)?;
            let mut nested = scope.clone();
            typecheck_block(body, &mut nested, return_type, functions, classes)?;
        }
    }
    Ok(())
}

fn infer_expr_type(
    expr: &Expr,
    scope: &HashMap<String, String>,
    functions: &HashMap<&str, FunctionSignature>,
    classes: &HashMap<&str, ClassSignature>,
) -> Result<String, RuntimeError> {
    match expr {
        Expr::Ident(name) => scope
            .get(name)
            .cloned()
            .or_else(|| {
                functions
                    .contains_key(name.as_str())
                    .then(|| "Function".to_string())
            })
            .map(Ok)
            .unwrap_or_else(|| bare_constructor_type(name, classes)),
        Expr::Member { base, field } => {
            let base_type = infer_expr_type(base, scope, functions, classes)?;
            if base_type == "Config" {
                return Ok("Function".to_string());
            }
            let Some(class) = classes.get(base_type.as_str()) else {
                return Err(RuntimeError::new(format!(
                    "cannot read field `{field}` from `{base_type}`"
                )));
            };
            class.fields.get(field).cloned().ok_or_else(|| {
                RuntimeError::new(format!("unknown field `{field}` on `{base_type}`"))
            })
        }
        Expr::String(_) => Ok("String".to_string()),
        Expr::Bool(_) => Ok("Bool".to_string()),
        Expr::Number(_) => Ok("Number".to_string()),
        Expr::Call { callee, args } => {
            let arg_types = args
                .iter()
                .map(|arg| infer_expr_type(arg, scope, functions, classes))
                .collect::<Result<Vec<_>, _>>()?;
            infer_call_type(callee, &arg_types, functions)
        }
        Expr::KeywordConstruct { callee, selector } => {
            let Some(class) = classes.get(callee.as_str()) else {
                return Err(RuntimeError::new(format!("unknown constructor `{callee}`")));
            };
            let arg_count = selector_argument_count(selector);
            if class.init_params.len() != arg_count {
                return Err(RuntimeError::new(format!(
                    "`{callee}` initializer expected {} arguments, got {arg_count}",
                    class.init_params.len()
                )));
            }
            for (index, piece) in selector.pieces.iter().enumerate() {
                if let Some(argument) = &piece.argument {
                    let actual = infer_expr_type(argument, scope, functions, classes)?;
                    require_argument_assignable(&class.init_params[index].name, &actual)?;
                }
            }
            Ok(callee.clone())
        }
        Expr::MessageSend { receiver, selector } => {
            let receiver_type = infer_expr_type(receiver, scope, functions, classes)?;
            typecheck_job_callback(&receiver_type, selector, functions)?;
            let mut arg_types = Vec::new();
            for piece in &selector.pieces {
                if let Some(argument) = &piece.argument {
                    arg_types.push(infer_expr_type(argument, scope, functions, classes)?);
                }
            }
            infer_message_type(&receiver_type, selector, &arg_types, classes)
        }
    }
}

fn infer_call_type(
    callee: &Expr,
    arg_types: &[String],
    functions: &HashMap<&str, FunctionSignature>,
) -> Result<String, RuntimeError> {
    match callee {
        Expr::Ident(name) if name == "println" => Ok("Unit".to_string()),
        Expr::Ident(name) => {
            let Some(function) = functions.get(name.as_str()) else {
                return Err(RuntimeError::new(format!("unknown function `{name}`")));
            };
            if function.params.len() != arg_types.len() {
                return Err(RuntimeError::new(format!(
                    "`{name}` expected {} arguments, got {}",
                    function.params.len(),
                    arg_types.len()
                )));
            }
            for (expected, actual) in function.params.iter().zip(arg_types) {
                require_argument_assignable(&expected.name, actual)?;
            }
            Ok(function.return_type.clone())
        }
        Expr::Member { .. } => infer_static_call_type(&callable_name(callee), arg_types),
        _ => Err(RuntimeError::new("unsupported call target")),
    }
}

fn infer_static_call_type(name: &str, arg_types: &[String]) -> Result<String, RuntimeError> {
    if name == "Result.ok" {
        if arg_types.len() != 1 {
            return Err(RuntimeError::new(format!(
                "`Result.ok` expected 1 arguments, got {}",
                arg_types.len()
            )));
        }
        return Ok(format!("Result<{}, Never>", arg_types[0]));
    }

    if name == "Result.err" {
        if arg_types.len() != 1 {
            return Err(RuntimeError::new(format!(
                "`Result.err` expected 1 arguments, got {}",
                arg_types.len()
            )));
        }
        return Ok(format!("Result<Never, {}>", arg_types[0]));
    }

    let signature = match name {
        "Api.new" => ("Api", host_params(&[])),
        "Config.get" => ("String", host_params(&["String"])),
        "Config.set" => ("Unit", host_params(&["String", "String"])),
        "Harness.name" => ("String", host_params(&[])),
        "Harness.activate" => ("Unit", host_params(&["String"])),
        "Session.issue" | "Session.subject" | "Session.csrf" | "Session.role" => {
            ("String", host_borrowed_params(&["String"]))
        }
        "Session.issueRole" => ("String", host_borrowed_params(&["String", "String"])),
        "Session.validateCsrf" => ("Bool", host_borrowed_params(&["String", "String"])),
        "Session.hasRole" => ("Bool", host_borrowed_params(&["String", "String"])),
        "Audit.record" => (
            "Unit",
            host_borrowed_params(&["String", "String", "String"]),
        ),
        "Payment.verifyWebhook" => ("Bool", host_borrowed_params(&["String", "String"])),
        "Payment.verifyWebhookAt" => (
            "Bool",
            host_borrowed_params(&["String", "String", "Number"]),
        ),
        "Payment.checkoutRedirect" => ("Response", host_borrowed_params(&["String"])),
        "Payment.createCheckout" => (
            "Response",
            host_borrowed_params(&["String", "Number", "String", "String"]),
        ),
        "Clock.now" => ("Number", host_params(&[])),
        "Id.new" => ("String", host_params(&[])),
        "Number.parse" => ("Number", host_borrowed_params(&["String"])),
        "Number.parseOr" => ("Number", host_borrowed_params(&["String", "Number"])),
        "Number.toString" => ("String", host_params(&["Number"])),
        "Number.isPositive" => ("Bool", host_params(&["Number"])),
        "Number.add" | "Number.subtract" => ("Number", host_params(&["Number", "Number"])),
        "String.concat" => ("String", host_borrowed_params(&["String", "String"])),
        "String.firstLine" | "String.afterFirstLine" => {
            ("String", host_borrowed_params(&["String"]))
        }
        "String.startsWith" => ("Bool", host_borrowed_params(&["String", "String"])),
        "String.equals" => ("Bool", host_borrowed_params(&["String", "String"])),
        "String.compare" => ("Number", host_borrowed_params(&["String", "String"])),
        "String.codepoint" => ("Number", host_borrowed_params(&["String"])),
        "String.fromCodepoint" => ("String", host_params(&["Number"])),
        "String.isEmpty" => ("Bool", host_borrowed_params(&["String"])),
        "String.firstChar" | "String.afterFirstChar" => {
            ("String", host_borrowed_params(&["String"]))
        }
        "String.isWhitespace" | "String.isIdentifierStart" | "String.isIdentifierContinue" => {
            ("Bool", host_borrowed_params(&["String"]))
        }
        "String.isDigit" => ("Bool", host_borrowed_params(&["String"])),
        "Http.post" => (
            "Response",
            host_borrowed_params(&["String", "String", "String"]),
        ),
        "Json.object" | "Json.array" => ("Json", host_params(&[])),
        "Json.parse" => ("Json", host_borrowed_params(&["String"])),
        "TokenBuffer.new" => ("TokenBuffer", host_params(&[])),
        "SourceCursor.new" => ("SourceCursor", host_borrowed_params(&["String"])),
        "TokenCursor.new" => ("TokenCursor", host_borrowed_params(&["String"])),
        "File.read" => ("String", host_borrowed_params(&["String"])),
        "File.exists" => ("Bool", host_borrowed_params(&["String"])),
        "Database.open" => ("Database", host_params(&["String"])),
        "Compiler.lex" => ("String", host_borrowed_params(&["String"])),
        "Compiler.ast" => ("String", host_borrowed_params(&["String"])),
        "Compiler.lower" => ("String", host_borrowed_params(&["String"])),
        "Compiler.typeCheck" => ("String", host_borrowed_params(&["String"])),
        "Compiler.bytecode" => ("String", host_borrowed_params(&["String"])),
        "Compiler.symbolIndex" => ("String", host_params(&["String"])),
        "Response.text" | "Response.json" | "Response.html" | "Response.redirect" => {
            ("Response", host_params(&["String"]))
        }
        "Response.status" => ("Response", host_params(&["Number", "String"])),
        "Response.file" => ("Response", host_params(&["String", "String"])),
        "Media.mime" => ("String", host_params(&["String"])),
        "Media.saveBase64" => ("String", host_params(&["String", "String"])),
        "Media.saveBase64WithDelegate" => ("String", host_params(&["String", "String", "Object"])),
        "Model.available" | "Model.active" => ("String", host_params(&[])),
        "Model.use" | "Model.dependency" => ("String", host_params(&["String"])),
        "Model.require" => ("LocalModel", host_params(&["String"])),
        "EmbeddingModel.available" => ("String", host_params(&[])),
        "EmbeddingModel.status" => ("String", host_params(&["String"])),
        "EmbeddingModel.require" => ("EmbeddingModel", host_params(&["String"])),
        "ImageModel.available" => ("String", host_params(&[])),
        "ImageModel.status" => ("String", host_params(&["String"])),
        "ImageModel.require" => ("ImageModel", host_params(&["String"])),
        "ImageModel.native" => ("ImageModel", host_params(&[])),
        "Tool.available" => ("String", host_params(&[])),
        "Tool.named" => ("Tool", host_params(&["String"])),
        "Tool.register" => ("Tool", host_params(&["String", "Function"])),
        "Tool.registerRemote" => (
            "Tool",
            host_borrowed_params(&["String", "String", "String"]),
        ),
        "Service.peers" | "Service.registry" => ("String", host_params(&[])),
        "Service.check" => ("String", host_params(&["String"])),
        "Service.discover" | "Service.route" => ("Peer", host_params(&["String"])),
        "Service.advertise" => ("Peer", host_params(&["String", "String"])),
        "Job.start" => ("Job<String>", host_params(&["String"])),
        "Job.list" => ("String", host_params(&[])),
        "Job.summary" => ("String", host_params(&[])),
        "Job.listStatus" => ("String", host_params(&["String"])),
        "Job.status" | "Job.result" | "Job.cancel" | "Job.await" | "Job.stage" | "Job.json" => {
            ("String", host_params(&["Number"]))
        }
        "Job.progress" => ("Number", host_params(&["Number"])),
        _ => return Err(RuntimeError::new(format!("unknown function `{name}`"))),
    };

    if signature.1.len() != arg_types.len() {
        return Err(RuntimeError::new(format!(
            "`{name}` expected {} arguments, got {}",
            signature.1.len(),
            arg_types.len()
        )));
    }
    for (expected, actual) in signature.1.iter().zip(arg_types) {
        require_argument_assignable(&expected.name, actual)?;
    }
    Ok(signature.0.to_string())
}

fn infer_message_type(
    receiver_type: &str,
    selector: &Selector,
    arg_types: &[String],
    classes: &HashMap<&str, ClassSignature>,
) -> Result<String, RuntimeError> {
    let name = selector_name(selector);

    if let Some((ok_type, error_type)) = result_type_args(receiver_type) {
        let signature = match name.as_str() {
            "isOk" | "isErr" => ("Bool".to_string(), host_params(&[])),
            "valueOr:" => (ok_type.to_string(), host_params(&[ok_type])),
            "errorOr:" => (error_type.to_string(), host_params(&[error_type])),
            _ => {
                return Err(RuntimeError::new(format!(
                    "`{receiver_type}` does not understand message `{name}`"
                )));
            }
        };

        if signature.1.len() != arg_types.len() {
            return Err(RuntimeError::new(format!(
                "`{receiver_type}.{name}` expected {} arguments, got {}",
                signature.1.len(),
                arg_types.len()
            )));
        }
        for (expected, actual) in signature.1.iter().zip(arg_types) {
            require_argument_assignable(&expected.name, actual)?;
        }
        return Ok(signature.0);
    }

    if let Some(class) = classes.get(receiver_type) {
        let Some(message) = class.messages.get(&name) else {
            return Err(RuntimeError::new(format!(
                "`{receiver_type}` does not understand message `{name}`"
            )));
        };
        if message.params.len() != arg_types.len() {
            return Err(RuntimeError::new(format!(
                "`{receiver_type}.{name}` expected {} arguments, got {}",
                message.params.len(),
                arg_types.len()
            )));
        }
        for (expected, actual) in message.params.iter().zip(arg_types) {
            require_argument_assignable(&expected.name, actual)?;
        }
        return Ok(message.return_type.clone());
    }

    let signature = match (receiver_type, name.as_str()) {
        ("Request", "method") | ("Request", "path") | ("Request", "body") => {
            ("String".to_string(), host_params(&[]))
        }
        ("Request", "form:")
        | ("Request", "query:")
        | ("Request", "param:")
        | ("Request", "cookie:")
        | ("Request", "header:") => ("String".to_string(), host_params(&["String"])),
        ("Json", "string:") => ("String".to_string(), host_borrowed_params(&["String"])),
        ("Json", "number:") => ("Number".to_string(), host_borrowed_params(&["String"])),
        ("Json", "bool:") => ("Bool".to_string(), host_borrowed_params(&["String"])),
        ("Json", "object:") => ("Json".to_string(), host_borrowed_params(&["String"])),
        ("Json", "array:") => ("String".to_string(), host_borrowed_params(&["String"])),
        ("Json", "setString:value:") => (
            "Unit".to_string(),
            host_borrowed_params(&["String", "String"]),
        ),
        ("Json", "setNumber:value:") => (
            "Unit".to_string(),
            host_borrowed_params(&["String", "Number"]),
        ),
        ("Json", "setBool:value:") => (
            "Unit".to_string(),
            host_borrowed_params(&["String", "Bool"]),
        ),
        ("Json", "setJson:value:") => (
            "Unit".to_string(),
            host_borrowed_params(&["String", "Json"]),
        ),
        ("Json", "appendString:") => ("Unit".to_string(), host_borrowed_params(&["String"])),
        ("Json", "appendNumber:") => ("Unit".to_string(), host_params(&["Number"])),
        ("Json", "appendJson:") => ("Unit".to_string(), host_borrowed_params(&["Json"])),
        ("Json", "encode") => ("String".to_string(), host_params(&[])),
        ("TokenBuffer", "append:") => ("Unit".to_string(), host_borrowed_params(&["String"])),
        ("TokenBuffer", "next") => ("String".to_string(), host_params(&[])),
        ("TokenBuffer", "reset") => ("Unit".to_string(), host_params(&[])),
        ("TokenBuffer", "count") => ("Number".to_string(), host_params(&[])),
        ("TokenBuffer", "isEmpty") => ("Bool".to_string(), host_params(&[])),
        ("TokenBuffer", "join") => ("String".to_string(), host_params(&[])),
        ("TokenBuffer", "text") => ("String".to_string(), host_params(&[])),
        ("SourceCursor", "peek") | ("SourceCursor", "next") => {
            ("String".to_string(), host_params(&[]))
        }
        ("SourceCursor", "isEmpty") => ("Bool".to_string(), host_params(&[])),
        ("TokenCursor", "peek") | ("TokenCursor", "next") => {
            ("String".to_string(), host_params(&[]))
        }
        ("TokenCursor", "remaining") | ("TokenCursor", "callTokens") => {
            ("String".to_string(), host_params(&[]))
        }
        ("TokenCursor", "tokenAt:") | ("TokenCursor", "callTokensAfter:") => {
            ("String".to_string(), host_params(&["Number"]))
        }
        ("TokenCursor", "isEmpty") => ("Bool".to_string(), host_params(&[])),
        ("Response", "withCookie:value:") => {
            ("Response".to_string(), host_params(&["String", "String"]))
        }
        ("Api", "get:use:")
        | ("Api", "post:use:")
        | ("Api", "put:use:")
        | ("Api", "patch:use:")
        | ("Api", "delete:use:") => ("Unit".to_string(), host_params(&["String", "Function"])),
        ("Api", "listen:") => ("Unit".to_string(), host_params(&["Number"])),
        ("LocalModel", "complete:") => ("String".to_string(), host_params(&["String"])),
        ("LocalModel", "stream:") => ("Response".to_string(), host_params(&["String"])),
        ("LocalModel", "stream:image:") => {
            ("Response".to_string(), host_params(&["String", "String"]))
        }
        ("LocalModel", "completeJob:") => ("Job<String>".to_string(), host_params(&["String"])),
        ("LocalModel", "completeJob:image:") => (
            "Job<String>".to_string(),
            host_params(&["String", "String"]),
        ),
        ("EmbeddingModel", "embed:") => ("String".to_string(), host_params(&["String"])),
        ("EmbeddingModel", "embedJob:") => ("Job<String>".to_string(), host_params(&["String"])),
        ("ImageModel", "generate:") => ("Response".to_string(), host_params(&["String"])),
        ("ImageModel", "enqueue:") => ("Job<String>".to_string(), host_params(&["String"])),
        ("ImageModel", "generateJob:delegate:") => (
            "Job<String>".to_string(),
            host_params(&["String", "Object"]),
        ),
        ("Database", "execute:parameters:") => {
            ("Number".to_string(), host_params(&["String", "String"]))
        }
        ("Database", "query:parameters:") => {
            ("String".to_string(), host_params(&["String", "String"]))
        }
        ("Database", "migrate:sql:") => ("Bool".to_string(), host_params(&["String", "String"])),
        ("Database", "transaction:") => ("Number".to_string(), host_params(&["String"])),
        ("Database", "backup:") => ("String".to_string(), host_params(&["String"])),
        ("Database", "restore:") => ("Bool".to_string(), host_params(&["String"])),
        ("Database", "transitionOrder:from:to:") => (
            "Bool".to_string(),
            host_params(&["String", "String", "String"]),
        ),
        ("Database", "checkoutDetails:customer:") => {
            ("String".to_string(), host_params(&["String", "String"]))
        }
        ("Database", "addCartItem:customer:product:quantity:") => (
            "Bool".to_string(),
            host_borrowed_params(&["String", "String", "String", "Number"]),
        ),
        ("Database", "prepareCheckout:customer:order:provider:") => (
            "String".to_string(),
            host_params(&["String", "String", "String", "String"]),
        ),
        ("Database", "reserveInventory:product:quantity:expiresAt:") => (
            "Bool".to_string(),
            host_params(&["String", "String", "Number", "Number"]),
        ),
        ("Database", "releaseReservations:") => ("Number".to_string(), host_params(&["String"])),
        ("Database", "releaseExpiredReservations:") => {
            ("Number".to_string(), host_params(&["Number"]))
        }
        ("Database", "consumeReservations:") => ("Number".to_string(), host_params(&["String"])),
        ("Database", "recordPaymentEvent:provider:order:eventType:payload:") => (
            "Bool".to_string(),
            host_params(&["String", "String", "String", "String", "String"]),
        ),
        ("Database", "finalizePayment:provider:order:event:payload:") => (
            "Bool".to_string(),
            host_params(&["String", "String", "String", "String", "String"]),
        ),
        ("Database", "finalizeRefund:provider:order:event:payload:") => (
            "Bool".to_string(),
            host_params(&["String", "String", "String", "String", "String"]),
        ),
        ("Database", "locator") => ("String".to_string(), host_params(&[])),
        ("Database", "close") => ("Unit".to_string(), host_params(&[])),
        ("Tool", "name") => ("String".to_string(), host_params(&[])),
        ("Tool", "invoke:") => ("String".to_string(), host_params(&["String"])),
        ("Peer", "name") | ("Peer", "address") | ("Peer", "health") => {
            ("String".to_string(), host_params(&[]))
        }
        ("Peer", "send:path:body:retries:") => (
            "String".to_string(),
            host_params(&["String", "String", "Number"]),
        ),
        ("Peer", "routeJob:body:retries:delegate:") => (
            "String".to_string(),
            host_params(&["String", "String", "Number", "Object"]),
        ),
        (_, "id") | (_, "progress") if is_job_type(receiver_type) => {
            ("Number".to_string(), host_params(&[]))
        }
        (_, "name") | (_, "status") | (_, "stage") if is_job_type(receiver_type) => {
            ("String".to_string(), host_params(&[]))
        }
        (_, "result") if is_job_type(receiver_type) => {
            (job_result_type(receiver_type), host_params(&[]))
        }
        (_, "onComplete:") if is_job_type(receiver_type) => {
            ("Unit".to_string(), host_params(&["Function"]))
        }
        (_, "finish:") if is_job_type(receiver_type) => (
            "Unit".to_string(),
            vec![TypeSignature::owned(job_result_type(receiver_type))],
        ),
        _ => {
            return Err(RuntimeError::new(format!(
                "`{receiver_type}` does not understand message `{name}`"
            )));
        }
    };

    if signature.1.len() != arg_types.len() {
        return Err(RuntimeError::new(format!(
            "`{receiver_type}.{name}` expected {} arguments, got {}",
            signature.1.len(),
            arg_types.len()
        )));
    }
    for (expected, actual) in signature.1.iter().zip(arg_types) {
        require_argument_assignable(&expected.name, actual)?;
    }
    Ok(signature.0)
}

fn typecheck_job_callback(
    receiver_type: &str,
    selector: &Selector,
    functions: &HashMap<&str, FunctionSignature>,
) -> Result<(), RuntimeError> {
    if !is_job_type(receiver_type) || selector_name(selector) != "onComplete:" {
        return Ok(());
    }

    let args = selector_arguments(selector);
    if args.len() != 1 {
        return Ok(());
    }

    let Expr::Ident(handler_name) = args[0] else {
        return Err(RuntimeError::new(
            "`Job.onComplete:` requires a function handler",
        ));
    };
    let Some(handler) = functions.get(handler_name.as_str()) else {
        return Err(RuntimeError::new(format!(
            "unknown function `{handler_name}`"
        )));
    };

    if handler.params.len() != 1 {
        return Err(RuntimeError::new(format!(
            "`{handler_name}` must accept 1 argument for `Job.onComplete:`, got {}",
            handler.params.len()
        )));
    }

    let actual = &handler.params[0].name;
    if !is_assignable(actual, receiver_type) {
        return Err(RuntimeError::new(format!(
            "`{handler_name}` must accept `{receiver_type}` for `Job.onComplete:`, got `{actual}`"
        )));
    }

    if handler.return_type != "Unit" {
        return Err(RuntimeError::new(format!(
            "`{handler_name}` must return `Unit` for `Job.onComplete:`, got `{}`",
            handler.return_type
        )));
    }

    Ok(())
}

fn host_params(names: &[&str]) -> Vec<TypeSignature> {
    names
        .iter()
        .map(|name| TypeSignature::owned(*name))
        .collect()
}

fn host_borrowed_params(names: &[&str]) -> Vec<TypeSignature> {
    names
        .iter()
        .map(|name| TypeSignature::borrowed(*name))
        .collect()
}

fn infer_assignment_target_type(
    target: &Expr,
    scope: &HashMap<String, String>,
    classes: &HashMap<&str, ClassSignature>,
) -> Result<String, RuntimeError> {
    match target {
        Expr::Ident(name) => scope
            .get(name)
            .cloned()
            .ok_or_else(|| RuntimeError::new(format!("unknown binding `{name}`"))),
        Expr::Member { base, field } => {
            let base_type = infer_expr_type(base, scope, &HashMap::new(), classes)?;
            let Some(class) = classes.get(base_type.as_str()) else {
                return Err(RuntimeError::new(format!(
                    "cannot assign field `{field}` on `{base_type}`"
                )));
            };
            class.fields.get(field).cloned().ok_or_else(|| {
                RuntimeError::new(format!("unknown field `{field}` on `{base_type}`"))
            })
        }
        _ => Err(RuntimeError::new("invalid assignment target")),
    }
}

fn require_assignable(expected: &str, actual: &str) -> Result<(), RuntimeError> {
    if is_assignable(expected, actual) {
        Ok(())
    } else {
        Err(RuntimeError::new(format!(
            "type mismatch: expected `{expected}`, got `{actual}`"
        )))
    }
}

fn require_argument_assignable(expected: &str, actual: &str) -> Result<(), RuntimeError> {
    require_assignable(expected, actual)
}

fn is_assignable(expected: &str, actual: &str) -> bool {
    if expected == actual || expected == "Object" {
        return true;
    }

    let Some(expected_args) = result_type_args(expected) else {
        return false;
    };
    let Some(actual_args) = result_type_args(actual) else {
        return false;
    };

    result_branch_assignable(expected_args.0, actual_args.0)
        && result_branch_assignable(expected_args.1, actual_args.1)
}

fn result_branch_assignable(expected: &str, actual: &str) -> bool {
    actual == "Never" || expected == actual || expected == "Object"
}

fn result_type_args(type_name: &str) -> Option<(&str, &str)> {
    let inner = type_name
        .strip_prefix("Result<")
        .and_then(|rest| rest.strip_suffix('>'))?;
    let mut depth = 0usize;
    for (index, character) in inner.char_indices() {
        match character {
            '<' => depth += 1,
            '>' => depth = depth.checked_sub(1)?,
            ',' if depth == 0 => {
                let ok = inner[..index].trim();
                let error = inner[index + 1..].trim();
                return (!ok.is_empty() && !error.is_empty()).then_some((ok, error));
            }
            _ => {}
        }
    }
    None
}

fn is_job_type(type_name: &str) -> bool {
    type_name.starts_with("Job<") && type_name.ends_with('>')
}

fn job_result_type(type_name: &str) -> String {
    type_name
        .strip_prefix("Job<")
        .and_then(|rest| rest.strip_suffix('>'))
        .unwrap_or("String")
        .to_string()
}

#[derive(Debug, Clone)]
struct OwnershipBinding {
    ty: String,
    moved: bool,
    borrowed: bool,
}

fn ownership_check_function(
    function: &Function,
    functions: &HashMap<&str, FunctionSignature>,
    classes: &HashMap<&str, ClassSignature>,
) -> Result<(), RuntimeError> {
    let mut ownership = HashMap::new();
    for param in &function.params {
        ownership.insert(
            param.name.clone(),
            OwnershipBinding {
                ty: type_ref_name(&param.ty),
                moved: false,
                borrowed: param.ty.immutable_borrow || param.ty.mutable_borrow,
            },
        );
    }
    ownership_check_block(&function.body, &mut ownership, functions, classes)
}

fn ownership_check_class(
    class: &Class,
    functions: &HashMap<&str, FunctionSignature>,
    classes: &HashMap<&str, ClassSignature>,
) -> Result<(), RuntimeError> {
    for member in &class.members {
        match member {
            ClassMember::Field(_) => {}
            ClassMember::Init(init) => {
                let mut ownership = HashMap::from([(
                    "self".to_string(),
                    OwnershipBinding {
                        ty: class.name.clone(),
                        moved: false,
                        borrowed: false,
                    },
                )]);
                for param in &init.params {
                    ownership.insert(
                        param.name.clone(),
                        OwnershipBinding {
                            ty: type_ref_name(&param.ty),
                            moved: false,
                            borrowed: param.ty.immutable_borrow || param.ty.mutable_borrow,
                        },
                    );
                }
                ownership_check_block(&init.body, &mut ownership, functions, classes)?;
            }
            ClassMember::Message(method) => {
                let mut ownership = HashMap::from([(
                    "self".to_string(),
                    OwnershipBinding {
                        ty: class.name.clone(),
                        moved: false,
                        borrowed: false,
                    },
                )]);
                for piece in &method.selector.pieces {
                    if let Some(param) = &piece.parameter {
                        ownership.insert(
                            param.name.clone(),
                            OwnershipBinding {
                                ty: type_ref_name(&param.ty),
                                moved: false,
                                borrowed: param.ty.immutable_borrow || param.ty.mutable_borrow,
                            },
                        );
                    }
                }
                ownership_check_block(&method.body, &mut ownership, functions, classes)?;
            }
        }
    }
    Ok(())
}

fn ownership_check_block(
    block: &Block,
    ownership: &mut HashMap<String, OwnershipBinding>,
    functions: &HashMap<&str, FunctionSignature>,
    classes: &HashMap<&str, ClassSignature>,
) -> Result<(), RuntimeError> {
    for statement in &block.statements {
        ownership_check_stmt(statement, ownership, functions, classes)?;
    }
    Ok(())
}

fn ownership_check_stmt(
    statement: &Stmt,
    ownership: &mut HashMap<String, OwnershipBinding>,
    functions: &HashMap<&str, FunctionSignature>,
    classes: &HashMap<&str, ClassSignature>,
) -> Result<(), RuntimeError> {
    match statement {
        Stmt::Let { name, value } => {
            ownership_check_expr(value, ownership, functions, classes)?;
            let ty = infer_ownership_expr_type(value, ownership, functions, classes)?;
            let borrowed = ownership_expr_is_borrowed(value, ownership, functions, classes)?;
            move_value_expr_if_needed(value, ownership)?;
            ownership.insert(
                name.clone(),
                OwnershipBinding {
                    ty,
                    moved: false,
                    borrowed,
                },
            );
        }
        Stmt::TryLet { name, value } => {
            ownership_check_expr(value, ownership, functions, classes)?;
            let result_type = infer_ownership_expr_type(value, ownership, functions, classes)?;
            let Some((ok_type, _)) = result_type_args(&result_type) else {
                return Err(RuntimeError::new(format!(
                    "try expects `Result<T, E>`, got `{result_type}`"
                )));
            };
            move_value_expr_if_needed(value, ownership)?;
            ownership.insert(
                name.clone(),
                OwnershipBinding {
                    ty: ok_type.to_string(),
                    moved: false,
                    borrowed: false,
                },
            );
        }
        Stmt::Assign { target, value } => {
            ownership_check_expr(value, ownership, functions, classes)?;
            let borrowed = ownership_expr_is_borrowed(value, ownership, functions, classes)?;
            if borrowed && matches!(target, Expr::Member { .. }) {
                let name = root_ident(value).unwrap_or("value");
                return Err(RuntimeError::new(format!(
                    "cannot store borrowed value `{name}` in a field"
                )));
            }
            move_value_expr_if_needed(value, ownership)?;
            ownership_check_assignment_target(target, borrowed, ownership, functions, classes)?;
        }
        Stmt::Return(value) => {
            if let Some(value) = value {
                ownership_check_expr(value, ownership, functions, classes)?;
                if ownership_expr_is_borrowed(value, ownership, functions, classes)? {
                    let name = root_ident(value).unwrap_or("value");
                    return Err(RuntimeError::new(format!(
                        "cannot return borrowed value `{name}`"
                    )));
                }
                move_value_expr_if_needed(value, ownership)?;
            }
        }
        Stmt::Expr(expr) => {
            ownership_check_expr(expr, ownership, functions, classes)?;
        }
        Stmt::If {
            condition,
            then_block,
            else_block,
        } => {
            ownership_check_expr(condition, ownership, functions, classes)?;
            let initial = ownership.clone();
            let mut then_branch = initial.clone();
            ownership_check_block(then_block, &mut then_branch, functions, classes)?;
            let mut else_branch = initial.clone();
            if let Some(else_block) = else_block {
                ownership_check_block(else_block, &mut else_branch, functions, classes)?;
            }
            for (name, binding) in ownership.iter_mut() {
                let moved_in_then = then_branch.get(name).is_some_and(|value| value.moved);
                let moved_in_else = else_branch.get(name).is_some_and(|value| value.moved);
                let borrowed_in_then = then_branch.get(name).is_some_and(|value| value.borrowed);
                let borrowed_in_else = else_branch.get(name).is_some_and(|value| value.borrowed);
                binding.moved = binding.moved || moved_in_then || moved_in_else;
                binding.borrowed = binding.borrowed || borrowed_in_then || borrowed_in_else;
            }
        }
        Stmt::While { condition, body } => {
            ownership_check_expr(condition, ownership, functions, classes)?;
            let mut nested = ownership.clone();
            ownership_check_block(body, &mut nested, functions, classes)?;
            for (name, binding) in ownership.iter_mut() {
                if let Some(nested_binding) = nested.get(name) {
                    binding.moved = binding.moved || nested_binding.moved;
                    binding.borrowed = binding.borrowed || nested_binding.borrowed;
                }
            }
        }
    }
    Ok(())
}

fn ownership_check_expr(
    expr: &Expr,
    ownership: &mut HashMap<String, OwnershipBinding>,
    functions: &HashMap<&str, FunctionSignature>,
    classes: &HashMap<&str, ClassSignature>,
) -> Result<(), RuntimeError> {
    match expr {
        Expr::Ident(name) => ensure_not_moved(name, ownership),
        Expr::Member { base, .. } => ownership_check_expr(base, ownership, functions, classes),
        Expr::String(_) | Expr::Bool(_) | Expr::Number(_) => Ok(()),
        Expr::Call { callee, args } => {
            let params = call_param_signatures(callee, functions)?;
            let arg_refs = args.iter().collect::<Vec<_>>();
            ownership_check_arguments(&arg_refs, &params, ownership, functions, classes)
        }
        Expr::KeywordConstruct { callee, selector } => {
            let Some(class) = classes.get(callee.as_str()) else {
                return Ok(());
            };
            let args = selector_arguments(selector);
            ownership_check_arguments(&args, &class.init_params, ownership, functions, classes)
        }
        Expr::MessageSend { receiver, selector } => {
            ownership_check_expr(receiver, ownership, functions, classes)?;
            let receiver_type = infer_ownership_expr_type(receiver, ownership, functions, classes)?;
            let params = message_param_signatures(&receiver_type, selector, classes)?;
            let args = selector_arguments(selector);
            ownership_check_arguments(&args, &params, ownership, functions, classes)
        }
    }
}

fn ownership_check_assignment_target(
    target: &Expr,
    value_is_borrowed: bool,
    ownership: &mut HashMap<String, OwnershipBinding>,
    functions: &HashMap<&str, FunctionSignature>,
    classes: &HashMap<&str, ClassSignature>,
) -> Result<(), RuntimeError> {
    match target {
        Expr::Ident(name) => {
            if let Some(binding) = ownership.get_mut(name) {
                binding.moved = false;
                binding.borrowed = value_is_borrowed;
            }
            Ok(())
        }
        Expr::Member { base, .. } => ownership_check_expr(base, ownership, functions, classes),
        _ => Ok(()),
    }
}

fn move_value_expr_if_needed(
    expr: &Expr,
    ownership: &mut HashMap<String, OwnershipBinding>,
) -> Result<(), RuntimeError> {
    if let Expr::Ident(name) = expr {
        ensure_not_moved(name, ownership)?;
        if ownership.get(name).is_some_and(|binding| binding.borrowed) {
            return Ok(());
        }
        if ownership
            .get(name)
            .map(|binding| moves_by_value(&binding.ty))
            .unwrap_or(false)
        {
            if let Some(binding) = ownership.get_mut(name) {
                binding.moved = true;
            }
        }
    }
    Ok(())
}

fn ownership_expr_is_borrowed(
    expr: &Expr,
    ownership: &HashMap<String, OwnershipBinding>,
    functions: &HashMap<&str, FunctionSignature>,
    classes: &HashMap<&str, ClassSignature>,
) -> Result<bool, RuntimeError> {
    let borrowed = root_ident(expr)
        .and_then(|name| ownership.get(name))
        .is_some_and(|binding| binding.borrowed);
    if !borrowed {
        return Ok(false);
    }
    let ty = infer_ownership_expr_type(expr, ownership, functions, classes)?;
    Ok(!matches!(ty.as_str(), "Number" | "Int" | "Bool" | "Unit" | "Function"))
}

fn ownership_check_arguments(
    args: &[&Expr],
    params: &[TypeSignature],
    ownership: &mut HashMap<String, OwnershipBinding>,
    functions: &HashMap<&str, FunctionSignature>,
    classes: &HashMap<&str, ClassSignature>,
) -> Result<(), RuntimeError> {
    let mut immutable_borrows = HashSet::new();
    let mut mutable_borrows = HashSet::new();

    for (arg, param) in args.iter().zip(params) {
        ownership_check_expr(arg, ownership, functions, classes)?;
        if let Some(name) = root_ident(arg) {
            ensure_not_moved(name, ownership)?;
            let is_borrowed = ownership_expr_is_borrowed(arg, ownership, functions, classes)?;
            if param.mutable_borrow {
                if immutable_borrows.contains(name) || mutable_borrows.contains(name) {
                    return Err(RuntimeError::new(format!(
                        "cannot mutably borrow `{name}` while another borrow is active"
                    )));
                }
                mutable_borrows.insert(name.to_string());
            } else if param.immutable_borrow {
                if mutable_borrows.contains(name) {
                    return Err(RuntimeError::new(format!(
                        "cannot immutably borrow `{name}` while mutable borrow is active"
                    )));
                }
                immutable_borrows.insert(name.to_string());
            } else if is_borrowed {
                return Err(RuntimeError::new(format!(
                    "cannot pass borrowed value `{name}` to an owning parameter"
                )));
            } else if param.name == "__Move" {
                let should_move = ownership
                    .get(name)
                    .map(|binding| moves_by_value(&binding.ty))
                    .unwrap_or(false);
                if should_move {
                    if immutable_borrows.contains(name) || mutable_borrows.contains(name) {
                        return Err(RuntimeError::new(format!(
                            "cannot move `{name}` while borrowed"
                        )));
                    }
                    if let Some(binding) = ownership.get_mut(name) {
                        binding.moved = true;
                    }
                }
            } else if moves_by_value(&param.name) {
                if immutable_borrows.contains(name) || mutable_borrows.contains(name) {
                    return Err(RuntimeError::new(format!(
                        "cannot move `{name}` while borrowed"
                    )));
                }
                if let Some(binding) = ownership.get_mut(name) {
                    binding.moved = true;
                }
            }
        }
    }
    Ok(())
}

fn selector_arguments(selector: &Selector) -> Vec<&Expr> {
    selector
        .pieces
        .iter()
        .filter_map(|piece| piece.argument.as_ref())
        .collect()
}

fn call_param_signatures(
    callee: &Expr,
    functions: &HashMap<&str, FunctionSignature>,
) -> Result<Vec<TypeSignature>, RuntimeError> {
    match callee {
        Expr::Ident(name) if name == "println" => Ok(vec![TypeSignature::borrowed("Object")]),
        Expr::Ident(name) => functions
            .get(name.as_str())
            .map(|signature| signature.params.clone())
            .ok_or_else(|| RuntimeError::new(format!("unknown function `{name}`"))),
        Expr::Member { .. } => static_param_signatures(&callable_name(callee)),
        _ => Ok(Vec::new()),
    }
}

fn static_param_signatures(name: &str) -> Result<Vec<TypeSignature>, RuntimeError> {
    let params = match name {
        "Api.new"
        | "Harness.name"
        | "Model.available"
        | "Model.active"
        | "ImageModel.available"
        | "EmbeddingModel.available"
        | "Tool.available"
        | "Service.peers"
        | "Service.registry"
        | "Job.list"
        | "Job.summary"
        | "ImageModel.native"
        | "Clock.now"
        | "Id.new" => host_params(&[]),
        "Config.get"
        | "Harness.activate"
        | "Response.text"
        | "Response.json"
        | "Response.html"
        | "Response.redirect"
        | "Media.mime"
        | "Model.use"
        | "Model.dependency"
        | "Model.require"
        | "ImageModel.status"
        | "ImageModel.require"
        | "EmbeddingModel.status"
        | "EmbeddingModel.require"
        | "Tool.named"
        | "Service.discover"
        | "Service.check"
        | "Service.route"
        | "Job.start"
        | "Job.listStatus" => host_params(&["String"]),
        "File.read" | "File.exists" => host_borrowed_params(&["String"]),
        "Response.status" => host_params(&["Number", "String"]),
        "Database.open" => host_params(&["String"]),
        "Job.status" | "Job.result" | "Job.cancel" | "Job.await" | "Job.stage" | "Job.json" => {
            host_params(&["Number"])
        }
        "Job.progress" => host_params(&["Number"]),
        "Compiler.lex" | "Compiler.ast" | "Compiler.lower" | "Compiler.typeCheck"
        | "Compiler.bytecode" => host_borrowed_params(&["String"]),
        "Compiler.symbolIndex" => host_params(&["String"]),
        "Result.ok" | "Result.err" => host_params(&["__Move"]),
        "Session.issue" | "Session.subject" | "Session.csrf" | "Session.role" => {
            host_borrowed_params(&["String"])
        }
        "Config.set" | "Response.file" | "Media.saveBase64" => host_params(&["String", "String"]),
        "Session.issueRole" => host_borrowed_params(&["String", "String"]),
        "Session.validateCsrf" => host_borrowed_params(&["String", "String"]),
        "Session.hasRole" => host_borrowed_params(&["String", "String"]),
        "Audit.record" => host_borrowed_params(&["String", "String", "String"]),
        "Payment.verifyWebhook" => host_borrowed_params(&["String", "String"]),
        "Payment.verifyWebhookAt" => host_borrowed_params(&["String", "String", "Number"]),
        "Payment.checkoutRedirect" => host_borrowed_params(&["String"]),
        "Payment.createCheckout" => host_borrowed_params(&["String", "Number", "String", "String"]),
        "Number.parse" => host_borrowed_params(&["String"]),
        "Number.parseOr" => host_borrowed_params(&["String", "Number"]),
        "Number.toString" => host_params(&["Number"]),
        "Number.isPositive" => host_params(&["Number"]),
        "Number.add" | "Number.subtract" => host_params(&["Number", "Number"]),
        "String.concat" => host_borrowed_params(&["String", "String"]),
        "String.firstLine" | "String.afterFirstLine" | "String.isEmpty" => {
            host_borrowed_params(&["String"])
        }
        "String.startsWith" => host_borrowed_params(&["String", "String"]),
        "String.equals" | "String.compare" => host_borrowed_params(&["String", "String"]),
        "String.codepoint" => host_borrowed_params(&["String"]),
        "String.fromCodepoint" => host_params(&["Number"]),
        "String.firstChar"
        | "String.afterFirstChar"
        | "String.isWhitespace"
        | "String.isIdentifierStart"
        | "String.isIdentifierContinue"
        | "String.isDigit" => host_borrowed_params(&["String"]),
        "Http.post" => host_borrowed_params(&["String", "String", "String"]),
        "Json.object" | "Json.array" => host_params(&[]),
        "Json.parse" => host_borrowed_params(&["String"]),
        "TokenBuffer.new" => host_params(&[]),
        "SourceCursor.new" => host_borrowed_params(&["String"]),
        "TokenCursor.new" => host_borrowed_params(&["String"]),
        "Media.saveBase64WithDelegate" => host_params(&["String", "String", "Object"]),
        "Tool.register" => host_params(&["String", "Function"]),
        "Tool.registerRemote" => host_borrowed_params(&["String", "String", "String"]),
        "Service.advertise" => host_params(&["String", "String"]),
        _ => return Err(RuntimeError::new(format!("unknown function `{name}`"))),
    };
    Ok(params)
}

fn message_param_signatures(
    receiver_type: &str,
    selector: &Selector,
    classes: &HashMap<&str, ClassSignature>,
) -> Result<Vec<TypeSignature>, RuntimeError> {
    let name = selector_name(selector);
    if let Some((ok_type, error_type)) = result_type_args(receiver_type) {
        return match name.as_str() {
            "isOk" | "isErr" => Ok(host_params(&[])),
            "valueOr:" => Ok(host_params(&[ok_type])),
            "errorOr:" => Ok(host_params(&[error_type])),
            _ => Err(RuntimeError::new(format!(
                "`{receiver_type}` does not understand message `{name}`"
            ))),
        };
    }
    if let Some(class) = classes.get(receiver_type) {
        return class
            .messages
            .get(&name)
            .map(|signature| signature.params.clone())
            .ok_or_else(|| {
                RuntimeError::new(format!(
                    "`{receiver_type}` does not understand message `{name}`"
                ))
            });
    }

    let params = match (receiver_type, name.as_str()) {
        ("Request", "method") | ("Request", "path") | ("Request", "body") => host_params(&[]),
        ("Request", "form:")
        | ("Request", "query:")
        | ("Request", "param:")
        | ("Request", "cookie:")
        | ("Request", "header:") => host_params(&["String"]),
        ("Json", "string:")
        | ("Json", "number:")
        | ("Json", "bool:")
        | ("Json", "object:")
        | ("Json", "array:") => host_borrowed_params(&["String"]),
        ("Json", "setString:value:") => host_borrowed_params(&["String", "String"]),
        ("Json", "setNumber:value:") => host_borrowed_params(&["String", "Number"]),
        ("Json", "setBool:value:") => host_borrowed_params(&["String", "Bool"]),
        ("Json", "setJson:value:") => host_borrowed_params(&["String", "Json"]),
        ("Json", "appendString:") => host_borrowed_params(&["String"]),
        ("Json", "appendNumber:") => host_params(&["Number"]),
        ("Json", "appendJson:") => host_borrowed_params(&["Json"]),
        ("Json", "encode") => host_params(&[]),
        ("TokenBuffer", "append:") => host_borrowed_params(&["String"]),
        ("TokenBuffer", "next")
        | ("TokenBuffer", "reset")
        | ("TokenBuffer", "count")
        | ("TokenBuffer", "isEmpty")
        | ("TokenBuffer", "join")
        | ("TokenBuffer", "text") => host_params(&[]),
        ("SourceCursor", "peek") | ("SourceCursor", "next") | ("SourceCursor", "isEmpty") => {
            host_params(&[])
        }
        ("TokenCursor", "peek")
        | ("TokenCursor", "next")
        | ("TokenCursor", "isEmpty")
        | ("TokenCursor", "remaining")
        | ("TokenCursor", "callTokens") => host_params(&[]),
        ("TokenCursor", "tokenAt:") | ("TokenCursor", "callTokensAfter:") => {
            host_params(&["Number"])
        }
        ("Api", "get:use:")
        | ("Api", "post:use:")
        | ("Api", "put:use:")
        | ("Api", "patch:use:")
        | ("Api", "delete:use:") => host_params(&["String", "Function"]),
        ("Api", "listen:") => host_params(&["Number"]),
        ("LocalModel", "complete:") | ("LocalModel", "stream:") => host_params(&["String"]),
        ("LocalModel", "stream:image:") => host_params(&["String", "String"]),
        ("LocalModel", "completeJob:") => host_params(&["String"]),
        ("LocalModel", "completeJob:image:") => host_params(&["String", "String"]),
        ("EmbeddingModel", "embed:") => host_params(&["String"]),
        ("EmbeddingModel", "embedJob:") => host_params(&["String"]),
        ("ImageModel", "generate:") | ("ImageModel", "enqueue:") => host_params(&["String"]),
        ("ImageModel", "generateJob:delegate:") => host_params(&["String", "Object"]),
        ("Database", "execute:parameters:")
        | ("Database", "query:parameters:")
        | ("Database", "migrate:sql:") => host_params(&["String", "String"]),
        ("Database", "transaction:") => host_params(&["String"]),
        ("Database", "backup:") | ("Database", "restore:") => host_params(&["String"]),
        ("Database", "transitionOrder:from:to:") => host_params(&["String", "String", "String"]),
        ("Database", "checkoutDetails:customer:") => host_params(&["String", "String"]),
        ("Database", "addCartItem:customer:product:quantity:") => {
            host_borrowed_params(&["String", "String", "String", "Number"])
        }
        ("Database", "prepareCheckout:customer:order:provider:") => {
            host_params(&["String", "String", "String", "String"])
        }
        ("Database", "reserveInventory:product:quantity:expiresAt:") => {
            host_params(&["String", "String", "Number", "Number"])
        }
        ("Database", "releaseReservations:") => host_params(&["String"]),
        ("Database", "releaseExpiredReservations:") => host_params(&["Number"]),
        ("Database", "consumeReservations:") => host_params(&["String"]),
        ("Database", "recordPaymentEvent:provider:order:eventType:payload:") => {
            host_params(&["String", "String", "String", "String", "String"])
        }
        ("Database", "finalizePayment:provider:order:event:payload:") => {
            host_params(&["String", "String", "String", "String", "String"])
        }
        ("Database", "finalizeRefund:provider:order:event:payload:") => {
            host_params(&["String", "String", "String", "String", "String"])
        }
        ("Database", "locator") | ("Database", "close") => host_params(&[]),
        ("Tool", "name") => host_params(&[]),
        ("Tool", "invoke:") => host_params(&["String"]),
        ("Peer", "name") | ("Peer", "address") | ("Peer", "health") => host_params(&[]),
        ("Peer", "send:path:body:retries:") => host_params(&["String", "String", "Number"]),
        ("Peer", "routeJob:body:retries:delegate:") => {
            host_params(&["String", "String", "Number", "Object"])
        }
        (_, "id")
        | (_, "name")
        | (_, "status")
        | (_, "result")
        | (_, "progress")
        | (_, "stage")
            if is_job_type(receiver_type) =>
        {
            host_params(&[])
        }
        (_, "onComplete:") if is_job_type(receiver_type) => host_params(&["Function"]),
        (_, "finish:") if is_job_type(receiver_type) => {
            vec![TypeSignature::owned(job_result_type(receiver_type))]
        }
        _ => {
            return Err(RuntimeError::new(format!(
                "`{receiver_type}` does not understand message `{name}`"
            )));
        }
    };
    Ok(params)
}

fn bare_constructor_type(name: &str, classes: &HashMap<&str, ClassSignature>) -> Result<String, RuntimeError> {
    let class = classes.get(name).ok_or_else(|| RuntimeError::new(format!("unknown binding `{name}`")))?;
    if !class.init_params.is_empty() {
        return Err(RuntimeError::new(format!("`{name}` initializer expected {} arguments, got 0", class.init_params.len())));
    }
    Ok(name.to_string())
}

fn infer_ownership_expr_type(
    expr: &Expr,
    ownership: &HashMap<String, OwnershipBinding>,
    functions: &HashMap<&str, FunctionSignature>,
    classes: &HashMap<&str, ClassSignature>,
) -> Result<String, RuntimeError> {
    match expr {
        Expr::Ident(name) => ownership
            .get(name)
            .map(|binding| binding.ty.clone())
            .or_else(|| {
                functions
                    .contains_key(name.as_str())
                    .then(|| "Function".to_string())
            })
            .map(Ok)
            .unwrap_or_else(|| bare_constructor_type(name, classes)),
        Expr::Member { base, field } => {
            let base_type = infer_ownership_expr_type(base, ownership, functions, classes)?;
            let Some(class) = classes.get(base_type.as_str()) else {
                return Ok("Object".to_string());
            };
            class.fields.get(field).cloned().ok_or_else(|| {
                RuntimeError::new(format!("unknown field `{field}` on `{base_type}`"))
            })
        }
        Expr::String(_) => Ok("String".to_string()),
        Expr::Bool(_) => Ok("Bool".to_string()),
        Expr::Number(_) => Ok("Number".to_string()),
        Expr::Call { callee, .. } => match callee.as_ref() {
            Expr::Ident(name) if name == "println" => Ok("Unit".to_string()),
            Expr::Ident(name) => functions
                .get(name.as_str())
                .map(|signature| signature.return_type.clone())
                .ok_or_else(|| RuntimeError::new(format!("unknown function `{name}`"))),
            Expr::Member { .. } => static_call_return_type(&callable_name(callee)),
            _ => Ok("Object".to_string()),
        },
        Expr::KeywordConstruct { callee, .. } => Ok(callee.clone()),
        Expr::MessageSend { receiver, selector } => {
            let receiver_type = infer_ownership_expr_type(receiver, ownership, functions, classes)?;
            message_return_type(&receiver_type, selector, classes)
        }
    }
}

fn static_call_return_type(name: &str) -> Result<String, RuntimeError> {
    if name == "Result.ok" || name == "Result.err" {
        return Ok("Result<Object, Object>".to_string());
    }

    let return_type = match name {
        "Api.new" => "Api",
        "File.exists" => "Bool",
        "Database.open" => "Database",
        "Json.object" | "Json.array" | "Json.parse" => "Json",
        "TokenBuffer.new" => "TokenBuffer",
        "SourceCursor.new" => "SourceCursor",
        "TokenCursor.new" => "TokenCursor",
        "Config.get"
        | "Harness.name"
        | "File.read"
        | "Compiler.lex"
        | "Compiler.ast"
        | "Compiler.lower"
        | "Compiler.typeCheck"
        | "Compiler.bytecode"
        | "Compiler.symbolIndex"
        | "Media.mime"
        | "Model.available"
        | "Model.active"
        | "Model.use"
        | "Model.dependency"
        | "ImageModel.available"
        | "ImageModel.status"
        | "EmbeddingModel.available"
        | "EmbeddingModel.status"
        | "Tool.available"
        | "Service.peers"
        | "Service.registry"
        | "Job.list"
        | "Job.summary"
        | "Job.listStatus"
        | "Job.status"
        | "Job.result"
        | "Job.cancel"
        | "Job.await"
        | "Job.stage"
        | "Job.json" => "String",
        "Job.progress" => "Number",
        "Config.set" | "Harness.activate" => "Unit",
        "Session.issue" | "Session.subject" | "Session.csrf" | "Session.role"
        | "Session.issueRole" => "String",
        "Session.validateCsrf" => "Bool",
        "Session.hasRole" => "Bool",
        "Audit.record" => "Unit",
        "Payment.verifyWebhook" => "Bool",
        "Payment.verifyWebhookAt" => "Bool",
        "Payment.checkoutRedirect" => "Response",
        "Payment.createCheckout" => "Response",
        "Clock.now" => "Number",
        "Id.new" => "String",
        "Number.parse" => "Number",
        "Number.parseOr" => "Number",
        "Number.toString" => "String",
        "Number.isPositive" => "Bool",
        "Number.add" | "Number.subtract" => "Number",
        "String.concat" => "String",
        "String.compare" => "Number",
        "String.codepoint" => "Number",
        "String.fromCodepoint" => "String",
        "String.firstLine" | "String.afterFirstLine" => "String",
        "String.startsWith" | "String.equals" | "String.isEmpty" => "Bool",
        "String.firstChar" | "String.afterFirstChar" => "String",
        "String.isWhitespace"
        | "String.isIdentifierStart"
        | "String.isIdentifierContinue"
        | "String.isDigit" => "Bool",
        "Http.post" => "Response",
        "Response.text" | "Response.json" | "Response.html" | "Response.file"
        | "Response.redirect" | "Response.status" => "Response",
        "Media.saveBase64" | "Media.saveBase64WithDelegate" => "String",
        "Model.require" => "LocalModel",
        "EmbeddingModel.require" => "EmbeddingModel",
        "ImageModel.require" | "ImageModel.native" => "ImageModel",
        "Tool.named" | "Tool.register" | "Tool.registerRemote" => "Tool",
        "Service.discover" | "Service.advertise" | "Service.route" => "Peer",
        "Job.start" => "Job<String>",
        _ => return Err(RuntimeError::new(format!("unknown function `{name}`"))),
    };
    Ok(return_type.to_string())
}

fn message_return_type(
    receiver_type: &str,
    selector: &Selector,
    classes: &HashMap<&str, ClassSignature>,
) -> Result<String, RuntimeError> {
    let name = selector_name(selector);
    if let Some((ok_type, error_type)) = result_type_args(receiver_type) {
        return match name.as_str() {
            "isOk" | "isErr" => Ok("Bool".to_string()),
            "valueOr:" => Ok(ok_type.to_string()),
            "errorOr:" => Ok(error_type.to_string()),
            _ => Err(RuntimeError::new(format!(
                "`{receiver_type}` does not understand message `{name}`"
            ))),
        };
    }
    if let Some(class) = classes.get(receiver_type) {
        return class
            .messages
            .get(&name)
            .map(|signature| signature.return_type.clone())
            .ok_or_else(|| {
                RuntimeError::new(format!(
                    "`{receiver_type}` does not understand message `{name}`"
                ))
            });
    }
    let return_type = match (receiver_type, name.as_str()) {
        ("Request", "method") | ("Request", "path") | ("Request", "body") => "String".to_string(),
        ("Request", "form:")
        | ("Request", "query:")
        | ("Request", "param:")
        | ("Request", "cookie:")
        | ("Request", "header:") => "String".to_string(),
        ("Json", "string:") | ("Json", "array:") | ("Json", "encode") => "String".to_string(),
        ("Json", "number:") => "Number".to_string(),
        ("Json", "bool:") => "Bool".to_string(),
        ("Json", "object:") => "Json".to_string(),
        ("Json", "setString:value:")
        | ("Json", "setNumber:value:")
        | ("Json", "setBool:value:")
        | ("Json", "setJson:value:")
        | ("Json", "appendString:")
        | ("Json", "appendNumber:")
        | ("Json", "appendJson:") => "Unit".to_string(),
        ("TokenBuffer", "append:") | ("TokenBuffer", "reset") => "Unit".to_string(),
        ("TokenBuffer", "next") => "String".to_string(),
        ("TokenBuffer", "count") => "Number".to_string(),
        ("TokenBuffer", "isEmpty") => "Bool".to_string(),
        ("TokenBuffer", "join") => "String".to_string(),
        ("TokenBuffer", "text") => "String".to_string(),
        ("SourceCursor", "peek") | ("SourceCursor", "next") => "String".to_string(),
        ("SourceCursor", "isEmpty") => "Bool".to_string(),
        ("TokenCursor", "peek")
        | ("TokenCursor", "next")
        | ("TokenCursor", "remaining")
        | ("TokenCursor", "callTokens") => "String".to_string(),
        ("TokenCursor", "tokenAt:") | ("TokenCursor", "callTokensAfter:") => "String".to_string(),
        ("TokenCursor", "isEmpty") => "Bool".to_string(),
        ("Api", "get:use:")
        | ("Api", "post:use:")
        | ("Api", "put:use:")
        | ("Api", "patch:use:")
        | ("Api", "delete:use:")
        | ("Api", "listen:") => "Unit".to_string(),
        ("LocalModel", "complete:") => "String".to_string(),
        ("LocalModel", "stream:")
        | ("LocalModel", "stream:image:")
        | ("ImageModel", "generate:") => "Response".to_string(),
        ("LocalModel", "completeJob:") | ("LocalModel", "completeJob:image:") => {
            "Job<String>".to_string()
        }
        ("ImageModel", "enqueue:") => "Job<String>".to_string(),
        ("ImageModel", "generateJob:delegate:") => "Job<String>".to_string(),
        ("EmbeddingModel", "embed:") => "String".to_string(),
        ("EmbeddingModel", "embedJob:") => "Job<String>".to_string(),
        ("Database", "execute:parameters:") => "Number".to_string(),
        ("Database", "query:parameters:") | ("Database", "locator") => "String".to_string(),
        ("Database", "migrate:sql:") => "Bool".to_string(),
        ("Database", "transaction:") => "Number".to_string(),
        ("Database", "backup:") => "String".to_string(),
        ("Database", "restore:") => "Bool".to_string(),
        ("Database", "transitionOrder:from:to:") => "Bool".to_string(),
        ("Database", "checkoutDetails:customer:") => "String".to_string(),
        ("Database", "addCartItem:customer:product:quantity:") => "Bool".to_string(),
        ("Database", "prepareCheckout:customer:order:provider:") => "String".to_string(),
        ("Database", "reserveInventory:product:quantity:expiresAt:") => "Bool".to_string(),
        ("Database", "releaseReservations:") => "Number".to_string(),
        ("Database", "releaseExpiredReservations:") => "Number".to_string(),
        ("Database", "consumeReservations:") => "Number".to_string(),
        ("Database", "recordPaymentEvent:provider:order:eventType:payload:") => "Bool".to_string(),
        ("Database", "finalizePayment:provider:order:event:payload:") => "Bool".to_string(),
        ("Database", "finalizeRefund:provider:order:event:payload:") => "Bool".to_string(),
        ("Database", "close") => "Unit".to_string(),
        ("Peer", "name")
        | ("Peer", "address")
        | ("Peer", "health")
        | ("Peer", "routeJob:body:retries:delegate:")
        | ("Peer", "send:path:body:retries:") => "String".to_string(),
        (_, "id") | (_, "progress") if is_job_type(receiver_type) => "Number".to_string(),
        (_, "name") | (_, "status") | (_, "stage") if is_job_type(receiver_type) => {
            "String".to_string()
        }
        (_, "result") if is_job_type(receiver_type) => job_result_type(receiver_type),
        (_, "onComplete:") | (_, "finish:") if is_job_type(receiver_type) => "Unit".to_string(),
        _ => {
            return Err(RuntimeError::new(format!(
                "`{receiver_type}` does not understand message `{name}`"
            )));
        }
    };
    Ok(return_type)
}

fn root_ident(expr: &Expr) -> Option<&str> {
    match expr {
        Expr::Ident(name) => Some(name.as_str()),
        Expr::Member { base, .. } => root_ident(base),
        _ => None,
    }
}

fn ensure_not_moved(
    name: &str,
    ownership: &HashMap<String, OwnershipBinding>,
) -> Result<(), RuntimeError> {
    if ownership
        .get(name)
        .map(|binding| binding.moved)
        .unwrap_or(false)
    {
        Err(RuntimeError::new(format!("use of moved value `{name}`")))
    } else {
        Ok(())
    }
}

fn moves_by_value(type_name: &str) -> bool {
    !matches!(
        type_name,
        "Bool" | "Number" | "Int" | "Unit" | "Function" | "Object"
    )
}

fn typecheck_protocol(
    protocol: &Protocol,
    known_types: &HashSet<String>,
) -> Result<(), RuntimeError> {
    let mut requirements = HashSet::new();
    for requirement in &protocol.requirements {
        match requirement {
            ProtocolRequirement::Message(selector) => {
                insert_unique(
                    &mut requirements,
                    &method_selector_name(selector),
                    "protocol requirement",
                )?;
                typecheck_method_selector(selector, known_types)?;
            }
        }
    }
    Ok(())
}

fn typecheck_method_selector(
    selector: &MethodSelector,
    known_types: &HashSet<String>,
) -> Result<(), RuntimeError> {
    let mut params = HashSet::new();
    for piece in &selector.pieces {
        if let Some(param) = &piece.parameter {
            insert_unique(&mut params, &param.name, "message parameter")?;
            typecheck_type_ref(&param.ty, known_types)?;
        }
    }
    Ok(())
}

fn typecheck_type_ref(
    type_ref: &TypeRef,
    known_types: &HashSet<String>,
) -> Result<(), RuntimeError> {
    if !known_types.contains(&type_ref.name) {
        Err(RuntimeError::new(format!(
            "unknown type `{}`",
            type_ref.name
        )))?;
    }

    match type_ref.name.as_str() {
        "Result" if type_ref.args.len() != 2 => {
            return Err(RuntimeError::new(format!(
                "`Result` expects 2 type arguments, got {}",
                type_ref.args.len()
            )));
        }
        "Job" if type_ref.args.len() != 1 => {
            return Err(RuntimeError::new(format!(
                "`Job` expects 1 type arguments, got {}",
                type_ref.args.len()
            )));
        }
        "Result" | "Job" => {}
        _ if !type_ref.args.is_empty() => {
            return Err(RuntimeError::new(format!(
                "`{}` does not accept type arguments",
                type_ref.name
            )));
        }
        _ => {}
    }

    for arg in &type_ref.args {
        typecheck_type_ref(arg, known_types)?;
    }

    if type_ref.name == "Job" && !is_cross_boundary_type(&type_ref.args[0]) {
        return Err(RuntimeError::new(format!(
            "`Job` result type `{}` is not safe to transfer across an async boundary",
            type_ref_name(&type_ref.args[0])
        )));
    }

    Ok(())
}

fn is_cross_boundary_type(type_ref: &TypeRef) -> bool {
    match type_ref.name.as_str() {
        "String" | "Bool" | "Int" | "Number" | "Unit" | "Json" | "Never" => {
            type_ref.args.is_empty()
        }
        "Result" => type_ref.args.len() == 2 && type_ref.args.iter().all(is_cross_boundary_type),
        _ => false,
    }
}

fn type_ref_name(type_ref: &TypeRef) -> String {
    let mut name = type_ref.name.clone();
    if !type_ref.args.is_empty() {
        name.push('<');
        name.push_str(
            &type_ref
                .args
                .iter()
                .map(type_ref_name)
                .collect::<Vec<_>>()
                .join(", "),
        );
        name.push('>');
    }
    name
}

fn insert_unique(
    seen: &mut HashSet<String>,
    name: &str,
    description: &str,
) -> Result<(), RuntimeError> {
    if seen.insert(name.to_string()) {
        Ok(())
    } else {
        Err(RuntimeError::new(format!(
            "duplicate {description} `{name}`"
        )))
    }
}

fn method_selector_name(selector: &MethodSelector) -> String {
    selector
        .pieces
        .iter()
        .map(|piece| {
            if piece.parameter.is_some() {
                format!("{}:", piece.label)
            } else {
                piece.label.clone()
            }
        })
        .collect::<Vec<_>>()
        .join("")
}

fn method_selector_conforms(implementation: &MethodSelector, requirement: &MethodSelector) -> bool {
    implementation.pieces.len() == requirement.pieces.len()
        && implementation.pieces.iter().zip(&requirement.pieces).all(
            |(implementation, requirement)| {
                implementation.label == requirement.label
                    && match (&implementation.parameter, &requirement.parameter) {
                        (None, None) => true,
                        (Some(implementation), Some(requirement)) => {
                            implementation.ty == requirement.ty
                        }
                        _ => false,
                    }
            },
        )
}

fn token_kind_name(kind: &TokenKind) -> &'static str {
    match kind {
        TokenKind::Ident(_) => "ident",
        TokenKind::String(_) => "string",
        TokenKind::Number(_) => "number",
        TokenKind::Import => "import",
        TokenKind::Fn => "fn",
        TokenKind::Class => "class",
        TokenKind::Protocol => "protocol",
        TokenKind::Var => "var",
        TokenKind::Init => "init",
        TokenKind::Msg => "msg",
        TokenKind::Let => "let",
        TokenKind::Try => "try",
        TokenKind::If => "if",
        TokenKind::Else => "else",
        TokenKind::While => "while",
        TokenKind::Return => "return",
        TokenKind::True => "true",
        TokenKind::False => "false",
        TokenKind::Mut => "mut",
        TokenKind::LParen => "(",
        TokenKind::RParen => ")",
        TokenKind::LBrace => "{",
        TokenKind::RBrace => "}",
        TokenKind::LBracket => "[",
        TokenKind::RBracket => "]",
        TokenKind::Colon => ":",
        TokenKind::Semicolon => ";",
        TokenKind::Comma => ",",
        TokenKind::Dot => ".",
        TokenKind::Amp => "&",
        TokenKind::Eq => "=",
        TokenKind::Less => "<",
        TokenKind::Greater => ">",
        TokenKind::Arrow => "->",
        TokenKind::Eof => "eof",
    }
}

fn format_value(value: &Value) -> String {
    match value {
        Value::Bool(value) => value.to_string(),
        Value::Number(value) => value.to_string(),
        Value::String(value) => value.clone(),
        Value::Object(object) => format!("<{}>", object.class_name),
        Value::FunctionRef(name) => format!("<fn {name}>"),
        Value::Api(_) => "<Api>".to_string(),
        Value::LocalModel(model) => format!("<LocalModel {}>", model.model),
        Value::EmbeddingModel(model) => format!("<EmbeddingModel {}>", model.model),
        Value::ImageModel(_) => "<ImageModel>".to_string(),
        Value::Database(database) => format!("<Database {}>", database.locator),
        Value::Tool(tool) => format!("<Tool {}>", tool.name),
        Value::Peer(peer) => format!("<Peer {} {}>", peer.name, peer.address),
        Value::Job(job) => format!("<Job #{} {}>", job.id, job_status_name(&job.status)),
        Value::Result(result) if result.value.is_some() => "<Result.ok>".to_string(),
        Value::Result(_) => "<Result.err>".to_string(),
        Value::Json(value) => value.borrow().to_string(),
        Value::TokenBuffer(buffer) => format!("<TokenBuffer {}>", buffer.borrow().tokens.len()),
        Value::SourceCursor(cursor) => format!("<SourceCursor {}>", cursor.borrow().cursor),
        Value::TokenCursor(cursor) => format!("<TokenCursor {}>", cursor.borrow().cursor),
        Value::Request(_) => "<Request>".to_string(),
        Value::Response(response) => match &response.body {
            ResponseBody::Text(body) => body.clone(),
            ResponseBody::Binary(bytes) => format!("<binary response {} bytes>", bytes.len()),
            ResponseBody::Redirect(target) => format!("<redirect {target}>"),
            ResponseBody::Cookie { .. } => "<response with secure cookie>".to_string(),
            ResponseBody::OllamaStream(_) => "<streaming response>".to_string(),
            ResponseBody::JobEventStream(_) => "<job event stream>".to_string(),
        },
        Value::Unit => "()".to_string(),
    }
}

fn type_name(value: &Value) -> &'static str {
    match value {
        Value::Bool(_) => "Bool",
        Value::Number(_) => "Int",
        Value::String(_) => "String",
        Value::Object(_) => "Object",
        Value::FunctionRef(_) => "Function",
        Value::Api(_) => "Api",
        Value::LocalModel(_) => "LocalModel",
        Value::EmbeddingModel(_) => "EmbeddingModel",
        Value::ImageModel(_) => "ImageModel",
        Value::Database(_) => "Database",
        Value::Tool(_) => "Tool",
        Value::Peer(_) => "Peer",
        Value::Job(_) => "Job",
        Value::Result(_) => "Result",
        Value::Json(_) => "Json",
        Value::TokenBuffer(_) => "TokenBuffer",
        Value::SourceCursor(_) => "SourceCursor",
        Value::TokenCursor(_) => "TokenCursor",
        Value::Request(_) => "Request",
        Value::Response(_) => "Response",
        Value::Unit => "Unit",
    }
}

fn callable_name(expr: &Expr) -> String {
    match expr {
        Expr::Ident(name) => name.clone(),
        Expr::Member { base, field } => format!("{}.{}", callable_name(base), field),
        _ => "<expression>".to_string(),
    }
}

fn image_backend_name(provider: &ImageModelProvider) -> &'static str {
    match provider {
        ImageModelProvider::Native => "native-image",
        ImageModelProvider::Onnx => "onnx-diffusion",
    }
}

fn local_model_backend_name(provider: &LocalModelProvider) -> &'static str {
    match provider {
        LocalModelProvider::Ollama => "ollama-text",
    }
}

fn embedding_model_backend_name(provider: &EmbeddingModelProvider) -> &'static str {
    match provider {
        EmbeddingModelProvider::Ollama => "ollama-embedding",
    }
}

fn missing_onnx_diffusion_files(model_path: &Path) -> Vec<&'static str> {
    [
        "model_index.json",
        "scheduler/scheduler_config.json",
        "text_encoder/config.json",
        "text_encoder/model.onnx",
        "text_encoder/model.onnx_data",
        "text_encoder_2/config.json",
        "text_encoder_2/model.onnx",
        "text_encoder_2/model.onnx_data",
        "tokenizer/special_tokens_map.json",
        "tokenizer/tokenizer_config.json",
        "tokenizer/vocab.json",
        "tokenizer/merges.txt",
        "tokenizer_2/special_tokens_map.json",
        "tokenizer_2/tokenizer_config.json",
        "tokenizer_2/vocab.json",
        "tokenizer_2/merges.txt",
        "unet/config.json",
        "unet/model.onnx",
        "unet/model.onnx_data",
        "vae_decoder/config.json",
        "vae_decoder/model.onnx",
        "vae_decoder/model.onnx_data",
    ]
    .iter()
    .filter(|required| !model_path.join(required).exists())
    .copied()
    .collect()
}

pub fn onnx_image_backend_ready_for_host(model_path: &str) -> Result<(), String> {
    let path = Path::new(model_path);
    if !path.exists() {
        return Err(format!("model directory is missing at `{model_path}`"));
    }

    let missing_files = missing_onnx_diffusion_files(path);
    if !missing_files.is_empty() {
        return Err(format!(
            "missing ONNX model files ({})",
            missing_files.join(",")
        ));
    }

    check_onnx_executor(model_path).map_err(|error| error.message)
}

fn job_status_name(status: &JobStatus) -> &'static str {
    match status {
        JobStatus::Pending => "pending",
        JobStatus::Running => "running",
        JobStatus::Complete => "complete",
        JobStatus::Failed => "failed",
        JobStatus::Canceled => "canceled",
    }
}

fn parse_job_status(status: &str) -> Result<JobStatus, RuntimeError> {
    match status {
        "pending" => Ok(JobStatus::Pending),
        "running" => Ok(JobStatus::Running),
        "complete" => Ok(JobStatus::Complete),
        "failed" => Ok(JobStatus::Failed),
        "canceled" => Ok(JobStatus::Canceled),
        _ => Err(RuntimeError::new(format!("unknown job status `{status}`"))),
    }
}

fn job_is_terminal(status: &JobStatus) -> bool {
    matches!(
        status,
        JobStatus::Complete | JobStatus::Failed | JobStatus::Canceled
    )
}

fn expect_arity(name: &str, expected: usize, actual: usize) -> Result<(), RuntimeError> {
    if expected == actual {
        Ok(())
    } else {
        Err(RuntimeError::new(format!(
            "`{name}` expected {expected} arguments, got {actual}"
        )))
    }
}

fn expect_string(value: Value, context: &str) -> Result<String, RuntimeError> {
    match value {
        Value::String(value) => Ok(value),
        other => Err(RuntimeError::new(format!(
            "`{context}` expected String, got {}",
            type_name(&other)
        ))),
    }
}

fn bounded_string_concat(left: &str, right: &str) -> Result<String, RuntimeError> {
    let length = left
        .len()
        .checked_add(right.len())
        .ok_or_else(|| RuntimeError::new("String.concat output is too large"))?;
    if length > MAX_STRING_COMPOSITION_BYTES {
        return Err(RuntimeError::new(format!(
            "String.concat output exceeds {MAX_STRING_COMPOSITION_BYTES} bytes"
        )));
    }

    let mut output = String::with_capacity(length);
    output.push_str(left);
    output.push_str(right);
    Ok(output)
}

fn bounded_json_encode(value: &JsonValue) -> Result<String, RuntimeError> {
    let output = serde_json::to_string(value)
        .map_err(|error| RuntimeError::new(format!("failed to encode JSON: {error}")))?;
    if output.len() > MAX_STRING_COMPOSITION_BYTES {
        return Err(RuntimeError::new(format!(
            "JSON encoding exceeds {MAX_STRING_COMPOSITION_BYTES} bytes"
        )));
    }
    Ok(output)
}

fn json_field<'a>(value: &'a JsonValue, key: &str) -> Result<&'a JsonValue, RuntimeError> {
    value
        .get(key)
        .ok_or_else(|| RuntimeError::new(format!("JSON object has no `{key}` field")))
}

fn expect_number(value: Value, context: &str) -> Result<i64, RuntimeError> {
    match value {
        Value::Number(value) => Ok(value),
        other => Err(RuntimeError::new(format!(
            "`{context}` expected Number, got {}",
            type_name(&other)
        ))),
    }
}

fn expect_job_id(value: Value, context: &str) -> Result<u64, RuntimeError> {
    match value {
        Value::Number(value) if value > 0 => Ok(value as u64),
        Value::Number(_) => Err(RuntimeError::new(format!(
            "`{context}` expected a positive job id"
        ))),
        other => Err(RuntimeError::new(format!(
            "`{context}` expected Number, got {}",
            type_name(&other)
        ))),
    }
}

fn expect_function(value: Value, context: &str) -> Result<String, RuntimeError> {
    match value {
        Value::FunctionRef(name) => Ok(name),
        other => Err(RuntimeError::new(format!(
            "`{context}` expected Function, got {}",
            type_name(&other)
        ))),
    }
}

fn expect_labeled_string(args: &[(String, Value)], label: &str) -> Result<String, RuntimeError> {
    args.iter()
        .find(|(arg_label, _)| arg_label == label)
        .map(|(_, value)| match value {
            Value::String(value) => Ok(value.clone()),
            other => Err(RuntimeError::new(format!(
                "`{label}:` expected String, got {}",
                type_name(other)
            ))),
        })
        .unwrap_or_else(|| Err(RuntimeError::new(format!("missing `{label}:` argument"))))
}

fn expect_labeled_number(args: &[(String, Value)], label: &str) -> Result<i64, RuntimeError> {
    args.iter()
        .find(|(arg_label, _)| arg_label == label)
        .map(|(_, value)| match value {
            Value::Number(value) => Ok(*value),
            other => Err(RuntimeError::new(format!(
                "`{label}:` expected Int, got {}",
                type_name(other)
            ))),
        })
        .unwrap_or_else(|| Err(RuntimeError::new(format!("missing `{label}:` argument"))))
}

fn expect_labeled_bool(args: &[(String, Value)], label: &str) -> Result<bool, RuntimeError> {
    args.iter()
        .find(|(arg_label, _)| arg_label == label)
        .map(|(_, value)| match value {
            Value::Bool(value) => Ok(*value),
            other => Err(RuntimeError::new(format!(
                "`{label}:` expected Bool, got {}",
                type_name(other)
            ))),
        })
        .unwrap_or_else(|| Err(RuntimeError::new(format!("missing `{label}:` argument"))))
}

fn expect_labeled_json(args: &[(String, Value)], label: &str) -> Result<JsonValue, RuntimeError> {
    args.iter()
        .find(|(arg_label, _)| arg_label == label)
        .map(|(_, value)| match value {
            Value::Json(value) => Ok(value.borrow().clone()),
            other => Err(RuntimeError::new(format!(
                "`{label}:` expected Json, got {}",
                type_name(other)
            ))),
        })
        .unwrap_or_else(|| Err(RuntimeError::new(format!("missing `{label}:` argument"))))
}

fn expect_labeled_value(args: &[(String, Value)], label: &str) -> Result<Value, RuntimeError> {
    args.iter()
        .find(|(arg_label, _)| arg_label == label)
        .map(|(_, value)| value.clone())
        .ok_or_else(|| RuntimeError::new(format!("missing `{label}:` argument")))
}

fn expect_labeled_function(args: &[(String, Value)], label: &str) -> Result<String, RuntimeError> {
    args.iter()
        .find(|(arg_label, _)| arg_label == label)
        .map(|(_, value)| match value {
            Value::FunctionRef(name) => Ok(name.clone()),
            other => Err(RuntimeError::new(format!(
                "`{label}:` expected Function, got {}",
                type_name(other)
            ))),
        })
        .unwrap_or_else(|| Err(RuntimeError::new(format!("missing `{label}:` argument"))))
}

fn normalize_response(value: Value) -> Result<ResponseValue, RuntimeError> {
    match value {
        Value::Response(response) => Ok(response),
        Value::String(body) => Ok(ResponseValue {
            status: 200,
            content_type: "text/plain; charset=utf-8".to_string(),
            body: ResponseBody::Text(body),
        }),
        other => Err(RuntimeError::new(format!(
            "route handler must return Response or String, got {}",
            type_name(&other)
        ))),
    }
}

fn health_response(route_count: usize) -> ResponseValue {
    ResponseValue {
        status: 200,
        content_type: "application/json".to_string(),
        body: ResponseBody::Text(format!(
            r#"{{"status":"ok","routes":{route_count},"service":"objective-oxide"}}"#
        )),
    }
}

fn not_found_response() -> ResponseValue {
    ResponseValue {
        status: 404,
        content_type: "text/plain; charset=utf-8".to_string(),
        body: ResponseBody::Text("not found".to_string()),
    }
}

fn internal_server_error_response() -> ResponseValue {
    ResponseValue {
        status: 500,
        content_type: "application/json".to_string(),
        body: ResponseBody::Text(r#"{"error":"internal server error"}"#.to_string()),
    }
}

fn fixed_time_equal(expected: &str, actual: &str) -> bool {
    let expected = expected.as_bytes();
    let actual = actual.as_bytes();
    let mut difference = expected.len() ^ actual.len();
    let width = expected.len().max(actual.len());
    for index in 0..width {
        difference |= usize::from(
            expected.get(index).copied().unwrap_or(0) ^ actual.get(index).copied().unwrap_or(0),
        );
    }
    difference == 0
}

fn media_response(route_path: &str) -> ResponseValue {
    let media_path = route_path.trim_start_matches('/');
    if let Err(error) = require_media_path(media_path) {
        return ResponseValue {
            status: 403,
            content_type: "application/json".to_string(),
            body: ResponseBody::Text(format!(
                r#"{{"error":"{}"}}"#,
                escape_json_string(&error.message)
            )),
        };
    }
    match fs::read(media_path) {
        Ok(bytes) => ResponseValue {
            status: 200,
            content_type: media_mime_type(media_path).to_string(),
            body: ResponseBody::Binary(bytes),
        },
        Err(_) => ResponseValue {
            status: 404,
            content_type: "application/json".to_string(),
            body: ResponseBody::Text(r#"{"error":"media not found"}"#.to_string()),
        },
    }
}

fn database_open(locator: &str) -> Result<DatabaseValue, RuntimeError> {
    let provider = if let Some(path) = locator.strip_prefix("sqlite://") {
        let path = sqlite_path(path);
        SqliteConnection::open(&path).map_err(|error| {
            RuntimeError::new(format!("failed to open SQLite database `{path}`: {error}"))
        })?;
        DatabaseProvider::Sqlite
    } else if locator.starts_with("postgres://") || locator.starts_with("postgresql://") {
        DatabaseProvider::Postgres
    } else {
        return Err(RuntimeError::new(
            "unsupported database locator; expected `sqlite://<path>` or `postgres://<connection-string>`",
        ));
    };

    Ok(DatabaseValue {
        provider,
        locator: locator.to_string(),
        closed: false,
    })
}

fn database_execute(
    database: &DatabaseValue,
    sql: &str,
    parameters: &str,
) -> Result<usize, RuntimeError> {
    database_is_open(database)?;
    let parameters = database_parameters(parameters)?;
    match database.provider {
        DatabaseProvider::Sqlite => {
            let path = database_sqlite_path(database)?;
            let connection = SqliteConnection::open(&path).map_err(|error| {
                RuntimeError::new(format!("failed to open SQLite database `{path}`: {error}"))
            })?;
            let values = sqlite_values(&parameters)?;
            connection
                .execute(sql, params_from_iter(values))
                .map_err(|error| RuntimeError::new(format!("SQLite execute failed: {error}")))
        }
        DatabaseProvider::Postgres => {
            let mut client = postgres_client(database)?;
            let values = postgres_values(&parameters)?;
            let params = postgres_references(&values);
            client
                .execute(&postgres_parameter_sql(sql)?, &params)
                .map(|count| count as usize)
                .map_err(|error| RuntimeError::new(format!("PostgreSQL execute failed: {error}")))
        }
    }
}

fn database_query(
    database: &DatabaseValue,
    sql: &str,
    parameters: &str,
) -> Result<String, RuntimeError> {
    database_is_open(database)?;
    let parameters = database_parameters(parameters)?;
    let rows = match database.provider {
        DatabaseProvider::Sqlite => sqlite_query(database, sql, &parameters)?,
        DatabaseProvider::Postgres => postgres_query(database, sql, &parameters)?,
    };
    serde_json::to_string(&rows)
        .map_err(|error| RuntimeError::new(format!("failed to encode database rows: {error}")))
}

fn database_migrate(database: &DatabaseValue, id: &str, sql: &str) -> Result<bool, RuntimeError> {
    database_is_open(database)?;
    if id.is_empty()
        || id.len() > 128
        || !id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
    {
        return Err(RuntimeError::new(
            "migration id must contain only letters, numbers, `_`, or `-`",
        ));
    }
    if sql.trim().is_empty() {
        return Err(RuntimeError::new("migration SQL cannot be empty"));
    }
    match database.provider {
        DatabaseProvider::Sqlite => {
            let path = database_sqlite_path(database)?;
            let mut connection = SqliteConnection::open(&path).map_err(|error| {
                RuntimeError::new(format!("failed to open SQLite database `{path}`: {error}"))
            })?;
            connection.execute_batch("CREATE TABLE IF NOT EXISTS _oox_migrations (id TEXT PRIMARY KEY, applied_at INTEGER NOT NULL)")
                .map_err(|error| RuntimeError::new(format!("SQLite migration setup failed: {error}")))?;
            let transaction = connection.transaction().map_err(|error| {
                RuntimeError::new(format!("SQLite migration transaction failed: {error}"))
            })?;
            let applied: Option<String> = transaction
                .query_row(
                    "SELECT id FROM _oox_migrations WHERE id = ?1",
                    [id],
                    |row| row.get(0),
                )
                .optional()
                .map_err(|error| {
                    RuntimeError::new(format!("SQLite migration lookup failed: {error}"))
                })?;
            if applied.is_some() {
                return Ok(false);
            }
            transaction.execute_batch(sql).map_err(|error| {
                RuntimeError::new(format!("SQLite migration `{id}` failed: {error}"))
            })?;
            transaction
                .execute(
                    "INSERT INTO _oox_migrations (id, applied_at) VALUES (?1, ?2)",
                    (id, unix_time_ms() as i64),
                )
                .map_err(|error| {
                    RuntimeError::new(format!("SQLite migration record failed: {error}"))
                })?;
            transaction.commit().map_err(|error| {
                RuntimeError::new(format!("SQLite migration commit failed: {error}"))
            })?;
            Ok(true)
        }
        DatabaseProvider::Postgres => {
            let mut client = postgres_client(database)?;
            let mut transaction = client.transaction().map_err(|error| {
                RuntimeError::new(format!("PostgreSQL migration transaction failed: {error}"))
            })?;
            transaction.batch_execute("CREATE TABLE IF NOT EXISTS _oox_migrations (id TEXT PRIMARY KEY, applied_at BIGINT NOT NULL)")
                .map_err(|error| RuntimeError::new(format!("PostgreSQL migration setup failed: {error}")))?;
            let applied = transaction
                .query_opt("SELECT id FROM _oox_migrations WHERE id = $1", &[&id])
                .map_err(|error| {
                    RuntimeError::new(format!("PostgreSQL migration lookup failed: {error}"))
                })?;
            if applied.is_some() {
                return Ok(false);
            }
            transaction.batch_execute(sql).map_err(|error| {
                RuntimeError::new(format!("PostgreSQL migration `{id}` failed: {error}"))
            })?;
            transaction
                .execute(
                    "INSERT INTO _oox_migrations (id, applied_at) VALUES ($1, $2)",
                    &[&id, &(unix_time_ms() as i64)],
                )
                .map_err(|error| {
                    RuntimeError::new(format!("PostgreSQL migration record failed: {error}"))
                })?;
            transaction.commit().map_err(|error| {
                RuntimeError::new(format!("PostgreSQL migration commit failed: {error}"))
            })?;
            Ok(true)
        }
    }
}

fn database_transaction(database: &DatabaseValue, source: &str) -> Result<usize, RuntimeError> {
    database_is_open(database)?;
    let statements = database_transaction_statements(source)?;
    match database.provider {
        DatabaseProvider::Sqlite => {
            let path = database_sqlite_path(database)?;
            let mut connection = SqliteConnection::open(&path).map_err(|error| {
                RuntimeError::new(format!("failed to open SQLite database `{path}`: {error}"))
            })?;
            let transaction = connection.transaction().map_err(|error| {
                RuntimeError::new(format!("SQLite transaction failed: {error}"))
            })?;
            let mut count = 0usize;
            for (sql, parameters) in statements {
                count += transaction
                    .execute(&sql, params_from_iter(sqlite_values(&parameters)?))
                    .map_err(|error| {
                        RuntimeError::new(format!("SQLite transaction statement failed: {error}"))
                    })?;
            }
            transaction.commit().map_err(|error| {
                RuntimeError::new(format!("SQLite transaction commit failed: {error}"))
            })?;
            Ok(count)
        }
        DatabaseProvider::Postgres => {
            let mut client = postgres_client(database)?;
            let mut transaction = client.transaction().map_err(|error| {
                RuntimeError::new(format!("PostgreSQL transaction failed: {error}"))
            })?;
            let mut count = 0usize;
            for (sql, parameters) in statements {
                let values = postgres_values(&parameters)?;
                let params = postgres_references(&values);
                let sql = postgres_parameter_sql(&sql)?;
                count += transaction.execute(&sql, &params).map_err(|error| {
                    RuntimeError::new(format!("PostgreSQL transaction statement failed: {error}"))
                })? as usize;
            }
            transaction.commit().map_err(|error| {
                RuntimeError::new(format!("PostgreSQL transaction commit failed: {error}"))
            })?;
            Ok(count)
        }
    }
}

fn database_backup(database: &DatabaseValue, name: &str) -> Result<String, RuntimeError> {
    database_is_open(database)?;
    let backup_path = database_backup_path(name)?;
    let _lock = DatabaseBackupLock::acquire(&backup_path, name)?;
    if backup_path.exists() {
        return Err(RuntimeError::new(format!(
            "database backup `{}` already exists",
            backup_path.display()
        )));
    }

    match database.provider {
        DatabaseProvider::Sqlite => {
            let source_path = database_sqlite_path(database)?;
            let source = SqliteConnection::open(&source_path).map_err(|error| {
                RuntimeError::new(format!(
                    "failed to open SQLite database `{source_path}`: {error}"
                ))
            })?;
            let temporary_path = database_backup_temporary_path(&backup_path)?;
            source
                .backup(DatabaseName::Main, &temporary_path, None)
                .map_err(|error| RuntimeError::new(format!("SQLite backup failed: {error}")))?;
            fs::rename(&temporary_path, &backup_path).map_err(|error| {
                RuntimeError::new(format!(
                    "failed to finalize database backup {}: {error}",
                    backup_path.display()
                ))
            })?;
            Ok(backup_path.to_string_lossy().to_string())
        }
        DatabaseProvider::Postgres => Err(RuntimeError::new(
            "PostgreSQL backups require the deployment provider snapshot workflow",
        )),
    }
}

fn database_restore(database: &DatabaseValue, name: &str) -> Result<bool, RuntimeError> {
    database_is_open(database)?;
    let backup_path = database_backup_path(name)?;
    if !backup_path.is_file() {
        return Err(RuntimeError::new(format!(
            "database backup `{}` does not exist",
            backup_path.display()
        )));
    }

    match database.provider {
        DatabaseProvider::Sqlite => {
            let destination_path = database_sqlite_path(database)?;
            let mut destination = SqliteConnection::open(&destination_path).map_err(|error| {
                RuntimeError::new(format!(
                    "failed to open SQLite database `{destination_path}`: {error}"
                ))
            })?;
            destination
                .restore(
                    DatabaseName::Main,
                    &backup_path,
                    None::<fn(rusqlite::backup::Progress)>,
                )
                .map_err(|error| RuntimeError::new(format!("SQLite restore failed: {error}")))?;
            Ok(true)
        }
        DatabaseProvider::Postgres => Err(RuntimeError::new(
            "PostgreSQL restores require the deployment provider snapshot workflow",
        )),
    }
}

fn database_backup_path(name: &str) -> Result<PathBuf, RuntimeError> {
    if name.is_empty()
        || name.len() > 128
        || !name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
    {
        return Err(RuntimeError::new(
            "database backup name must use letters, numbers, hyphens, or underscores",
        ));
    }
    let root = Path::new("build/backups");
    fs::create_dir_all(root).map_err(|error| {
        RuntimeError::new(format!("failed to create backup directory: {error}"))
    })?;
    Ok(root.join(format!("{name}.sqlite")))
}

fn database_backup_temporary_path(backup_path: &Path) -> Result<PathBuf, RuntimeError> {
    let parent = backup_path
        .parent()
        .ok_or_else(|| RuntimeError::new("database backup path has no parent directory"))?;
    let stem = backup_path
        .file_stem()
        .and_then(|value| value.to_str())
        .ok_or_else(|| RuntimeError::new("database backup path has no valid file name"))?;
    let mut nonce = [0u8; 12];
    rand::rng().fill_bytes(&mut nonce);
    Ok(parent.join(format!(".{stem}-{}.sqlite.tmp", hex_encode(&nonce))))
}

struct DatabaseBackupLock {
    path: PathBuf,
}

impl DatabaseBackupLock {
    fn acquire(backup_path: &Path, name: &str) -> Result<Self, RuntimeError> {
        let parent = backup_path
            .parent()
            .ok_or_else(|| RuntimeError::new("database backup path has no parent directory"))?;
        let path = parent.join(format!(".{name}.lock"));
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .map_err(|error| {
                RuntimeError::new(format!(
                    "database backup `{name}` is already running or has an unresolved lock: {error}"
                ))
            })?;
        Ok(Self { path })
    }
}

impl Drop for DatabaseBackupLock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

fn database_transaction_statements(
    source: &str,
) -> Result<Vec<(String, Vec<JsonValue>)>, RuntimeError> {
    let value: JsonValue = serde_json::from_str(source).map_err(|error| {
        RuntimeError::new(format!("transaction statements must be JSON: {error}"))
    })?;
    let JsonValue::Array(entries) = value else {
        return Err(RuntimeError::new(
            "transaction statements must be a JSON array",
        ));
    };
    if entries.is_empty() || entries.len() > 128 {
        return Err(RuntimeError::new(
            "transaction must contain between 1 and 128 statements",
        ));
    }
    entries
        .into_iter()
        .map(|entry| {
            let sql = entry
                .get("sql")
                .and_then(JsonValue::as_str)
                .filter(|sql| !sql.trim().is_empty())
                .ok_or_else(|| {
                    RuntimeError::new("transaction statement requires non-empty `sql`")
                })?;
            let parameters = entry
                .get("parameters")
                .cloned()
                .unwrap_or(JsonValue::Array(Vec::new()));
            let JsonValue::Array(parameters) = parameters else {
                return Err(RuntimeError::new(
                    "transaction statement `parameters` must be an array",
                ));
            };
            Ok((sql.to_string(), parameters))
        })
        .collect()
}

fn database_transition_order(
    database: &DatabaseValue,
    id: &str,
    from: &str,
    to: &str,
) -> Result<bool, RuntimeError> {
    database_is_open(database)?;
    if !valid_order_transition(from, to) {
        return Err(RuntimeError::new(format!(
            "invalid order transition `{from}` -> `{to}`"
        )));
    }
    let changed = match database.provider {
        DatabaseProvider::Sqlite => {
            let path = database_sqlite_path(database)?;
            let connection = SqliteConnection::open(&path).map_err(|error| {
                RuntimeError::new(format!("failed to open SQLite database `{path}`: {error}"))
            })?;
            connection
                .execute(
                    "UPDATE orders SET status = ?1, updated_at = ?2 WHERE id = ?3 AND status = ?4",
                    (to, unix_time_ms() as i64, id, from),
                )
                .map_err(|error| {
                    RuntimeError::new(format!("SQLite order transition failed: {error}"))
                })?
        }
        DatabaseProvider::Postgres => {
            let mut client = postgres_client(database)?;
            client
                .execute(
                    "UPDATE orders SET status = $1, updated_at = $2 WHERE id = $3 AND status = $4",
                    &[&to, &(unix_time_ms() as i64), &id, &from],
                )
                .map_err(|error| {
                    RuntimeError::new(format!("PostgreSQL order transition failed: {error}"))
                })? as usize
        }
    };
    Ok(changed == 1)
}

fn valid_order_transition(from: &str, to: &str) -> bool {
    matches!(
        (from, to),
        ("draft", "awaiting_payment")
            | ("draft", "canceled")
            | ("awaiting_payment", "paid")
            | ("awaiting_payment", "canceled")
            | ("paid", "fulfillment_pending")
            | ("paid", "refunded")
            | ("fulfillment_pending", "fulfilled")
            | ("fulfillment_pending", "refunded")
            | ("fulfilled", "refunded")
    )
}

fn database_checkout_details(
    database: &DatabaseValue,
    order_id: &str,
    customer_id: &str,
) -> Result<String, RuntimeError> {
    database_is_open(database)?;
    for (name, value) in [("order id", order_id), ("customer id", customer_id)] {
        if value.is_empty() || value.len() > 256 || value.contains(['\r', '\n']) {
            return Err(RuntimeError::new(format!(
                "checkout {name} must be a single line up to 256 characters"
            )));
        }
    }

    let details = match database.provider {
        DatabaseProvider::Sqlite => {
            let path = database_sqlite_path(database)?;
            let connection = SqliteConnection::open(&path).map_err(|error| {
                RuntimeError::new(format!("failed to open SQLite database `{path}`: {error}"))
            })?;
            connection
                .query_row(
                    "SELECT o.id, o.total_cents FROM orders o WHERE o.id = ?1 AND o.customer_id = ?2 AND o.status = 'awaiting_payment' AND EXISTS (SELECT 1 FROM inventory_reservations r WHERE r.order_id = o.id AND r.status = 'active')",
                    (order_id, customer_id),
                    |row| Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?)),
                )
                .optional()
                .map_err(|error| RuntimeError::new(format!("SQLite checkout lookup failed: {error}")))?
        }
        DatabaseProvider::Postgres => {
            let mut client = postgres_client(database)?;
            client
                .query_opt(
                    "SELECT o.id, o.total_cents FROM orders o WHERE o.id = $1 AND o.customer_id = $2 AND o.status = 'awaiting_payment' AND EXISTS (SELECT 1 FROM inventory_reservations r WHERE r.order_id = o.id AND r.status = 'active')",
                    &[&order_id, &customer_id],
                )
                .map_err(|error| RuntimeError::new(format!("PostgreSQL checkout lookup failed: {error}")))?
                .map(|row| (row.get::<_, String>(0), row.get::<_, i64>(1)))
        }
    };
    let Some((verified_order_id, total_cents)) = details else {
        return Err(RuntimeError::new(
            "checkout order is unavailable for this customer",
        ));
    };
    if total_cents <= 0 {
        return Err(RuntimeError::new(
            "checkout order amount must be greater than zero",
        ));
    }
    Ok(format!(
        r#"{{"orderId":"{}","amount":{total_cents}}}"#,
        escape_json_string(&verified_order_id)
    ))
}

const CHECKOUT_RESERVATION_TTL_MS: i64 = 15 * 60 * 1_000;

struct CheckoutCartItem {
    product_id: String,
    sku: String,
    name: String,
    quantity: i64,
    unit_price_cents: i64,
    currency: String,
    active: i64,
}

fn checkout_unavailable_json() -> String {
    "{\"ready\":false}".to_string()
}

fn checkout_ready_json(order_id: &str, amount: i64) -> String {
    format!(
        r#"{{"ready":true,"orderId":"{}","amount":{amount}}}"#,
        escape_json_string(order_id)
    )
}

fn validate_checkout_identifier(name: &str, value: &str) -> Result<(), RuntimeError> {
    if value.is_empty() || value.len() > 256 || value.contains(['\r', '\n']) {
        return Err(RuntimeError::new(format!(
            "checkout {name} must be a single line up to 256 characters"
        )));
    }
    Ok(())
}

fn database_add_cart_item(
    database: &DatabaseValue,
    cart_id: &str,
    customer_id: &str,
    product_id: &str,
    quantity: i64,
) -> Result<bool, RuntimeError> {
    database_is_open(database)?;
    if quantity <= 0 {
        return Ok(false);
    }
    validate_checkout_identifier("cart id", cart_id)?;
    validate_checkout_identifier("customer id", customer_id)?;
    validate_checkout_identifier("product id", product_id)?;
    let now = unix_time_ms() as i64;

    match database.provider {
        DatabaseProvider::Sqlite => {
            let path = database_sqlite_path(database)?;
            let mut connection = SqliteConnection::open(&path).map_err(|error| {
                RuntimeError::new(format!("failed to open SQLite database `{path}`: {error}"))
            })?;
            let transaction = connection
                .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
                .map_err(|error| {
                    RuntimeError::new(format!("SQLite cart transaction failed: {error}"))
                })?;
            let product: Option<(i64, String)> = transaction
                .query_row(
                    "SELECT price_cents, currency FROM products WHERE id = ?1 AND active = 1",
                    [product_id],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
                .optional()
                .map_err(|error| {
                    RuntimeError::new(format!("SQLite cart product lookup failed: {error}"))
                })?;
            let Some((price_cents, currency)) = product else {
                return Ok(false);
            };
            transaction.execute(
                "INSERT INTO carts (id, customer_id, status, currency, created_at, updated_at) VALUES (?1, ?2, 'active', ?3, ?4, ?4) ON CONFLICT(id) DO NOTHING",
                (cart_id, customer_id, &currency, now),
            ).map_err(|error| RuntimeError::new(format!("SQLite cart creation failed: {error}")))?;
            let cart: Option<(String, String, String)> = transaction
                .query_row(
                    "SELECT customer_id, status, currency FROM carts WHERE id = ?1",
                    [cart_id],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
                )
                .optional()
                .map_err(|error| {
                    RuntimeError::new(format!("SQLite cart lookup failed: {error}"))
                })?;
            let Some((owner, status, cart_currency)) = cart else {
                return Ok(false);
            };
            if owner != customer_id || status != "active" || cart_currency != currency {
                return Ok(false);
            }
            transaction.execute(
                "INSERT INTO cart_items (cart_id, product_id, quantity, unit_price_cents) VALUES (?1, ?2, ?3, ?4) ON CONFLICT(cart_id, product_id) DO UPDATE SET quantity = cart_items.quantity + excluded.quantity, unit_price_cents = excluded.unit_price_cents",
                (cart_id, product_id, quantity, price_cents),
            ).map_err(|error| RuntimeError::new(format!("SQLite cart item update failed: {error}")))?;
            transaction
                .execute(
                    "UPDATE carts SET updated_at = ?1 WHERE id = ?2",
                    (now, cart_id),
                )
                .map_err(|error| {
                    RuntimeError::new(format!("SQLite cart update failed: {error}"))
                })?;
            transaction.commit().map_err(|error| {
                RuntimeError::new(format!("SQLite cart commit failed: {error}"))
            })?;
            Ok(true)
        }
        DatabaseProvider::Postgres => {
            let mut client = postgres_client(database)?;
            let mut transaction = client.transaction().map_err(|error| {
                RuntimeError::new(format!("PostgreSQL cart transaction failed: {error}"))
            })?;
            let product = transaction
                .query_opt(
                    "SELECT price_cents, currency FROM products WHERE id = $1 AND active = 1 FOR SHARE",
                    &[&product_id],
                )
                .map_err(|error| RuntimeError::new(format!("PostgreSQL cart product lookup failed: {error}")))?
                .map(|row| (row.get::<_, i64>(0), row.get::<_, String>(1)));
            let Some((price_cents, currency)) = product else {
                return Ok(false);
            };
            transaction.execute(
                "INSERT INTO carts (id, customer_id, status, currency, created_at, updated_at) VALUES ($1, $2, 'active', $3, $4, $4) ON CONFLICT(id) DO NOTHING",
                &[&cart_id, &customer_id, &currency, &now],
            ).map_err(|error| RuntimeError::new(format!("PostgreSQL cart creation failed: {error}")))?;
            let cart = transaction
                .query_opt(
                    "SELECT customer_id, status, currency FROM carts WHERE id = $1 FOR UPDATE",
                    &[&cart_id],
                )
                .map_err(|error| {
                    RuntimeError::new(format!("PostgreSQL cart lookup failed: {error}"))
                })?
                .map(|row| {
                    (
                        row.get::<_, String>(0),
                        row.get::<_, String>(1),
                        row.get::<_, String>(2),
                    )
                });
            let Some((owner, status, cart_currency)) = cart else {
                return Ok(false);
            };
            if owner != customer_id || status != "active" || cart_currency != currency {
                return Ok(false);
            }
            transaction.execute(
                "INSERT INTO cart_items (cart_id, product_id, quantity, unit_price_cents) VALUES ($1, $2, $3, $4) ON CONFLICT(cart_id, product_id) DO UPDATE SET quantity = cart_items.quantity + EXCLUDED.quantity, unit_price_cents = EXCLUDED.unit_price_cents",
                &[&cart_id, &product_id, &quantity, &price_cents],
            ).map_err(|error| RuntimeError::new(format!("PostgreSQL cart item update failed: {error}")))?;
            transaction
                .execute(
                    "UPDATE carts SET updated_at = $1 WHERE id = $2",
                    &[&now, &cart_id],
                )
                .map_err(|error| {
                    RuntimeError::new(format!("PostgreSQL cart update failed: {error}"))
                })?;
            transaction.commit().map_err(|error| {
                RuntimeError::new(format!("PostgreSQL cart commit failed: {error}"))
            })?;
            Ok(true)
        }
    }
}

fn checkout_total(
    items: &[CheckoutCartItem],
    expected_item_count: usize,
    currency: &str,
) -> Result<Option<i64>, RuntimeError> {
    if items.is_empty() || items.len() != expected_item_count {
        return Ok(None);
    }
    let mut total = 0i64;
    for item in items {
        if item.active != 1
            || item.quantity <= 0
            || item.unit_price_cents < 0
            || item.currency != currency
        {
            return Ok(None);
        }
        let line_total = item
            .quantity
            .checked_mul(item.unit_price_cents)
            .ok_or_else(|| RuntimeError::new("checkout total exceeds supported range"))?;
        total = total
            .checked_add(line_total)
            .ok_or_else(|| RuntimeError::new("checkout total exceeds supported range"))?;
    }
    Ok((total > 0).then_some(total))
}

fn database_prepare_checkout(
    database: &DatabaseValue,
    cart_id: &str,
    customer_id: &str,
    order_id: &str,
    provider: &str,
) -> Result<String, RuntimeError> {
    database_is_open(database)?;
    validate_checkout_identifier("cart id", cart_id)?;
    validate_checkout_identifier("customer id", customer_id)?;
    validate_checkout_identifier("order id", order_id)?;
    validate_checkout_identifier("provider", provider)?;
    let now = unix_time_ms() as i64;
    let expires_at = now.saturating_add(CHECKOUT_RESERVATION_TTL_MS);

    match database.provider {
        DatabaseProvider::Sqlite => {
            let path = database_sqlite_path(database)?;
            let mut connection = SqliteConnection::open(&path).map_err(|error| {
                RuntimeError::new(format!("failed to open SQLite database `{path}`: {error}"))
            })?;
            let transaction = connection
                .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
                .map_err(|error| {
                    RuntimeError::new(format!("SQLite checkout transaction failed: {error}"))
                })?;
            let currency: Option<String> = transaction
                .query_row(
                    "UPDATE carts SET status = 'checked_out', updated_at = ?1 WHERE id = ?2 AND customer_id = ?3 AND status = 'active' RETURNING currency",
                    (now, cart_id, customer_id),
                    |row| row.get(0),
                )
                .optional()
                .map_err(|error| RuntimeError::new(format!("SQLite checkout cart update failed: {error}")))?;
            let Some(currency) = currency else {
                return Ok(checkout_unavailable_json());
            };
            let item_count: i64 = transaction
                .query_row(
                    "SELECT COUNT(*) FROM cart_items WHERE cart_id = ?1",
                    [cart_id],
                    |row| row.get(0),
                )
                .map_err(|error| {
                    RuntimeError::new(format!("SQLite checkout cart lookup failed: {error}"))
                })?;
            let mut statement = transaction
                .prepare("SELECT ci.product_id, p.sku, p.name, ci.quantity, p.price_cents, p.currency, p.active FROM cart_items ci JOIN products p ON p.id = ci.product_id JOIN inventory i ON i.product_id = ci.product_id WHERE ci.cart_id = ?1 ORDER BY ci.product_id")
                .map_err(|error| RuntimeError::new(format!("SQLite checkout item lookup failed: {error}")))?;
            let items = statement
                .query_map([cart_id], |row| {
                    Ok(CheckoutCartItem {
                        product_id: row.get(0)?,
                        sku: row.get(1)?,
                        name: row.get(2)?,
                        quantity: row.get(3)?,
                        unit_price_cents: row.get(4)?,
                        currency: row.get(5)?,
                        active: row.get(6)?,
                    })
                })
                .map_err(|error| {
                    RuntimeError::new(format!("SQLite checkout item query failed: {error}"))
                })?
                .collect::<Result<Vec<_>, _>>()
                .map_err(|error| {
                    RuntimeError::new(format!("SQLite checkout item decode failed: {error}"))
                })?;
            drop(statement);
            let Some(total) = checkout_total(&items, item_count as usize, &currency)? else {
                return Ok(checkout_unavailable_json());
            };
            transaction.execute(
                "INSERT INTO orders (id, customer_id, cart_id, status, currency, subtotal_cents, total_cents, payment_provider, created_at, updated_at) VALUES (?1, ?2, ?3, 'awaiting_payment', ?4, ?5, ?5, ?6, ?7, ?7)",
                (order_id, customer_id, cart_id, &currency, total, provider, now),
            ).map_err(|error| RuntimeError::new(format!("SQLite checkout order creation failed: {error}")))?;
            for item in &items {
                let reserved = transaction.execute(
                    "UPDATE inventory SET reserved_quantity = reserved_quantity + ?1, updated_at = ?2 WHERE product_id = ?3 AND available_quantity - reserved_quantity >= ?1",
                    (item.quantity, now, &item.product_id),
                ).map_err(|error| RuntimeError::new(format!("SQLite checkout inventory reservation failed: {error}")))?;
                if reserved != 1 {
                    return Ok(checkout_unavailable_json());
                }
                transaction.execute(
                    "INSERT INTO order_items (order_id, product_id, sku, name, quantity, unit_price_cents) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                    (order_id, &item.product_id, &item.sku, &item.name, item.quantity, item.unit_price_cents),
                ).map_err(|error| RuntimeError::new(format!("SQLite checkout item snapshot failed: {error}")))?;
                transaction.execute(
                    "INSERT INTO inventory_reservations (id, order_id, product_id, quantity, status, expires_at, created_at) VALUES (?1, ?2, ?3, ?4, 'active', ?5, ?6)",
                    (format!("{order_id}:{}", item.product_id), order_id, &item.product_id, item.quantity, expires_at, now),
                ).map_err(|error| RuntimeError::new(format!("SQLite checkout reservation record failed: {error}")))?;
            }
            transaction.commit().map_err(|error| {
                RuntimeError::new(format!("SQLite checkout commit failed: {error}"))
            })?;
            Ok(checkout_ready_json(order_id, total))
        }
        DatabaseProvider::Postgres => {
            let mut client = postgres_client(database)?;
            let mut transaction = client.transaction().map_err(|error| {
                RuntimeError::new(format!("PostgreSQL checkout transaction failed: {error}"))
            })?;
            let currency = transaction
                .query_opt(
                    "UPDATE carts SET status = 'checked_out', updated_at = $1 WHERE id = $2 AND customer_id = $3 AND status = 'active' RETURNING currency",
                    &[&now, &cart_id, &customer_id],
                )
                .map_err(|error| RuntimeError::new(format!("PostgreSQL checkout cart update failed: {error}")))?
                .map(|row| row.get::<_, String>(0));
            let Some(currency) = currency else {
                return Ok(checkout_unavailable_json());
            };
            let item_count: i64 = transaction
                .query_one(
                    "SELECT COUNT(*) FROM cart_items WHERE cart_id = $1",
                    &[&cart_id],
                )
                .map_err(|error| {
                    RuntimeError::new(format!("PostgreSQL checkout cart lookup failed: {error}"))
                })?
                .get(0);
            let rows = transaction.query(
                "SELECT ci.product_id, p.sku, p.name, ci.quantity, p.price_cents, p.currency, p.active FROM cart_items ci JOIN products p ON p.id = ci.product_id JOIN inventory i ON i.product_id = ci.product_id WHERE ci.cart_id = $1 ORDER BY ci.product_id FOR UPDATE OF i",
                &[&cart_id],
            ).map_err(|error| RuntimeError::new(format!("PostgreSQL checkout item lookup failed: {error}")))?;
            let items = rows
                .into_iter()
                .map(|row| CheckoutCartItem {
                    product_id: row.get(0),
                    sku: row.get(1),
                    name: row.get(2),
                    quantity: row.get(3),
                    unit_price_cents: row.get(4),
                    currency: row.get(5),
                    active: row.get(6),
                })
                .collect::<Vec<_>>();
            let Some(total) = checkout_total(&items, item_count as usize, &currency)? else {
                return Ok(checkout_unavailable_json());
            };
            transaction.execute(
                "INSERT INTO orders (id, customer_id, cart_id, status, currency, subtotal_cents, total_cents, payment_provider, created_at, updated_at) VALUES ($1, $2, $3, 'awaiting_payment', $4, $5, $5, $6, $7, $7)",
                &[&order_id, &customer_id, &cart_id, &currency, &total, &provider, &now],
            ).map_err(|error| RuntimeError::new(format!("PostgreSQL checkout order creation failed: {error}")))?;
            for item in &items {
                let reserved = transaction.execute(
                    "UPDATE inventory SET reserved_quantity = reserved_quantity + $1, updated_at = $2 WHERE product_id = $3 AND available_quantity - reserved_quantity >= $1",
                    &[&item.quantity, &now, &item.product_id],
                ).map_err(|error| RuntimeError::new(format!("PostgreSQL checkout inventory reservation failed: {error}")))?;
                if reserved != 1 {
                    return Ok(checkout_unavailable_json());
                }
                transaction.execute(
                    "INSERT INTO order_items (order_id, product_id, sku, name, quantity, unit_price_cents) VALUES ($1, $2, $3, $4, $5, $6)",
                    &[&order_id, &item.product_id, &item.sku, &item.name, &item.quantity, &item.unit_price_cents],
                ).map_err(|error| RuntimeError::new(format!("PostgreSQL checkout item snapshot failed: {error}")))?;
                transaction.execute(
                    "INSERT INTO inventory_reservations (id, order_id, product_id, quantity, status, expires_at, created_at) VALUES ($1, $2, $3, $4, 'active', $5, $6)",
                    &[&format!("{order_id}:{}", item.product_id), &order_id, &item.product_id, &item.quantity, &expires_at, &now],
                ).map_err(|error| RuntimeError::new(format!("PostgreSQL checkout reservation record failed: {error}")))?;
            }
            transaction.commit().map_err(|error| {
                RuntimeError::new(format!("PostgreSQL checkout commit failed: {error}"))
            })?;
            Ok(checkout_ready_json(order_id, total))
        }
    }
}

fn database_reserve_inventory(
    database: &DatabaseValue,
    order_id: &str,
    product_id: &str,
    quantity: i64,
    expires_at: i64,
) -> Result<bool, RuntimeError> {
    database_is_open(database)?;
    if quantity <= 0 || expires_at <= unix_time_ms() as i64 {
        return Err(RuntimeError::new(
            "reservation quantity must be positive and expiry must be in the future",
        ));
    }
    let reservation_id = format!("{order_id}:{product_id}");
    match database.provider {
        DatabaseProvider::Sqlite => {
            let path = database_sqlite_path(database)?;
            let mut connection = SqliteConnection::open(&path).map_err(|error| {
                RuntimeError::new(format!("failed to open SQLite database `{path}`: {error}"))
            })?;
            let transaction = connection.transaction().map_err(|error| {
                RuntimeError::new(format!("SQLite reservation transaction failed: {error}"))
            })?;
            let changed = transaction.execute(
                "UPDATE inventory SET reserved_quantity = reserved_quantity + ?1, updated_at = ?2 WHERE product_id = ?3 AND available_quantity - reserved_quantity >= ?1 AND EXISTS (SELECT 1 FROM orders WHERE id = ?4 AND status = 'awaiting_payment')",
                (quantity, unix_time_ms() as i64, product_id, order_id),
            ).map_err(|error| RuntimeError::new(format!("SQLite inventory reservation failed: {error}")))?;
            if changed == 0 {
                return Ok(false);
            }
            transaction.execute(
                "INSERT INTO inventory_reservations (id, order_id, product_id, quantity, status, expires_at, created_at) VALUES (?1, ?2, ?3, ?4, 'active', ?5, ?6)",
                (&reservation_id, order_id, product_id, quantity, expires_at, unix_time_ms() as i64),
            ).map_err(|error| RuntimeError::new(format!("SQLite reservation record failed: {error}")))?;
            transaction.commit().map_err(|error| {
                RuntimeError::new(format!("SQLite reservation commit failed: {error}"))
            })?;
            Ok(true)
        }
        DatabaseProvider::Postgres => {
            let mut client = postgres_client(database)?;
            let mut transaction = client.transaction().map_err(|error| {
                RuntimeError::new(format!(
                    "PostgreSQL reservation transaction failed: {error}"
                ))
            })?;
            let changed = transaction.execute(
                "UPDATE inventory SET reserved_quantity = reserved_quantity + $1, updated_at = $2 WHERE product_id = $3 AND available_quantity - reserved_quantity >= $1 AND EXISTS (SELECT 1 FROM orders WHERE id = $4 AND status = 'awaiting_payment')",
                &[&quantity, &(unix_time_ms() as i64), &product_id, &order_id],
            ).map_err(|error| RuntimeError::new(format!("PostgreSQL inventory reservation failed: {error}")))?;
            if changed == 0 {
                return Ok(false);
            }
            transaction.execute(
                "INSERT INTO inventory_reservations (id, order_id, product_id, quantity, status, expires_at, created_at) VALUES ($1, $2, $3, $4, 'active', $5, $6)",
                &[&reservation_id, &order_id, &product_id, &quantity, &expires_at, &(unix_time_ms() as i64)],
            ).map_err(|error| RuntimeError::new(format!("PostgreSQL reservation record failed: {error}")))?;
            transaction.commit().map_err(|error| {
                RuntimeError::new(format!("PostgreSQL reservation commit failed: {error}"))
            })?;
            Ok(true)
        }
    }
}

fn database_release_reservations(
    database: &DatabaseValue,
    order_id: &str,
) -> Result<usize, RuntimeError> {
    database_is_open(database)?;
    match database.provider {
        DatabaseProvider::Sqlite => {
            let path = database_sqlite_path(database)?;
            let mut connection = SqliteConnection::open(&path).map_err(|error| {
                RuntimeError::new(format!("failed to open SQLite database `{path}`: {error}"))
            })?;
            let transaction = connection.transaction().map_err(|error| {
                RuntimeError::new(format!("SQLite release transaction failed: {error}"))
            })?;
            let count: i64 = transaction.query_row(
                "SELECT COUNT(*) FROM inventory_reservations WHERE order_id = ?1 AND status = 'active'",
                [order_id], |row| row.get(0),
            ).map_err(|error| RuntimeError::new(format!("SQLite reservation lookup failed: {error}")))?;
            if count == 0 {
                return Ok(0);
            }
            transaction.execute(
                "UPDATE inventory SET reserved_quantity = reserved_quantity - COALESCE((SELECT SUM(quantity) FROM inventory_reservations WHERE order_id = ?1 AND product_id = inventory.product_id AND status = 'active'), 0), updated_at = ?2 WHERE product_id IN (SELECT product_id FROM inventory_reservations WHERE order_id = ?1 AND status = 'active')",
                (order_id, unix_time_ms() as i64),
            ).map_err(|error| RuntimeError::new(format!("SQLite inventory release failed: {error}")))?;
            transaction.execute(
                "UPDATE inventory_reservations SET status = 'released' WHERE order_id = ?1 AND status = 'active'",
                [order_id],
            ).map_err(|error| RuntimeError::new(format!("SQLite reservation release failed: {error}")))?;
            transaction.commit().map_err(|error| {
                RuntimeError::new(format!("SQLite release commit failed: {error}"))
            })?;
            Ok(count as usize)
        }
        DatabaseProvider::Postgres => {
            let mut client = postgres_client(database)?;
            let mut transaction = client.transaction().map_err(|error| {
                RuntimeError::new(format!("PostgreSQL release transaction failed: {error}"))
            })?;
            let count: i64 = transaction.query_one(
                "SELECT COUNT(*) FROM inventory_reservations WHERE order_id = $1 AND status = 'active'",
                &[&order_id],
            ).map_err(|error| RuntimeError::new(format!("PostgreSQL reservation lookup failed: {error}")))?.get(0);
            if count == 0 {
                return Ok(0);
            }
            transaction.execute(
                "UPDATE inventory i SET reserved_quantity = i.reserved_quantity - r.quantity, updated_at = $2 FROM (SELECT product_id, SUM(quantity) AS quantity FROM inventory_reservations WHERE order_id = $1 AND status = 'active' GROUP BY product_id) r WHERE i.product_id = r.product_id",
                &[&order_id, &(unix_time_ms() as i64)],
            ).map_err(|error| RuntimeError::new(format!("PostgreSQL inventory release failed: {error}")))?;
            transaction.execute(
                "UPDATE inventory_reservations SET status = 'released' WHERE order_id = $1 AND status = 'active'",
                &[&order_id],
            ).map_err(|error| RuntimeError::new(format!("PostgreSQL reservation release failed: {error}")))?;
            transaction.commit().map_err(|error| {
                RuntimeError::new(format!("PostgreSQL release commit failed: {error}"))
            })?;
            Ok(count as usize)
        }
    }
}

fn database_consume_reservations(
    database: &DatabaseValue,
    order_id: &str,
) -> Result<usize, RuntimeError> {
    database_is_open(database)?;
    match database.provider {
        DatabaseProvider::Sqlite => {
            let path = database_sqlite_path(database)?;
            let mut connection = SqliteConnection::open(&path).map_err(|error| {
                RuntimeError::new(format!("failed to open SQLite database `{path}`: {error}"))
            })?;
            let transaction = connection.transaction().map_err(|error| {
                RuntimeError::new(format!("SQLite consume transaction failed: {error}"))
            })?;
            let eligible: Option<String> = transaction
                .query_row(
                    "SELECT id FROM orders WHERE id = ?1 AND status = 'paid'",
                    [order_id],
                    |row| row.get(0),
                )
                .optional()
                .map_err(|error| {
                    RuntimeError::new(format!("SQLite order lookup failed: {error}"))
                })?;
            if eligible.is_none() {
                return Ok(0);
            }
            let count: i64 = transaction.query_row(
                "SELECT COUNT(*) FROM inventory_reservations WHERE order_id = ?1 AND status = 'active'",
                [order_id], |row| row.get(0),
            ).map_err(|error| RuntimeError::new(format!("SQLite reservation lookup failed: {error}")))?;
            if count == 0 {
                return Ok(0);
            }
            transaction.execute(
                "UPDATE inventory SET available_quantity = available_quantity - COALESCE((SELECT SUM(quantity) FROM inventory_reservations WHERE order_id = ?1 AND product_id = inventory.product_id AND status = 'active'), 0), reserved_quantity = reserved_quantity - COALESCE((SELECT SUM(quantity) FROM inventory_reservations WHERE order_id = ?1 AND product_id = inventory.product_id AND status = 'active'), 0), updated_at = ?2 WHERE product_id IN (SELECT product_id FROM inventory_reservations WHERE order_id = ?1 AND status = 'active')",
                (order_id, unix_time_ms() as i64),
            ).map_err(|error| RuntimeError::new(format!("SQLite inventory consume failed: {error}")))?;
            transaction.execute(
                "UPDATE inventory_reservations SET status = 'consumed' WHERE order_id = ?1 AND status = 'active'",
                [order_id],
            ).map_err(|error| RuntimeError::new(format!("SQLite reservation consume failed: {error}")))?;
            transaction.commit().map_err(|error| {
                RuntimeError::new(format!("SQLite consume commit failed: {error}"))
            })?;
            Ok(count as usize)
        }
        DatabaseProvider::Postgres => {
            let mut client = postgres_client(database)?;
            let mut transaction = client.transaction().map_err(|error| {
                RuntimeError::new(format!("PostgreSQL consume transaction failed: {error}"))
            })?;
            let eligible = transaction
                .query_opt(
                    "SELECT id FROM orders WHERE id = $1 AND status = 'paid'",
                    &[&order_id],
                )
                .map_err(|error| {
                    RuntimeError::new(format!("PostgreSQL order lookup failed: {error}"))
                })?;
            if eligible.is_none() {
                return Ok(0);
            }
            let count: i64 = transaction.query_one("SELECT COUNT(*) FROM inventory_reservations WHERE order_id = $1 AND status = 'active'", &[&order_id])
                .map_err(|error| RuntimeError::new(format!("PostgreSQL reservation lookup failed: {error}")))?.get(0);
            if count == 0 {
                return Ok(0);
            }
            transaction.execute(
                "UPDATE inventory i SET available_quantity = i.available_quantity - r.quantity, reserved_quantity = i.reserved_quantity - r.quantity, updated_at = $2 FROM (SELECT product_id, SUM(quantity) AS quantity FROM inventory_reservations WHERE order_id = $1 AND status = 'active' GROUP BY product_id) r WHERE i.product_id = r.product_id",
                &[&order_id, &(unix_time_ms() as i64)],
            ).map_err(|error| RuntimeError::new(format!("PostgreSQL inventory consume failed: {error}")))?;
            transaction.execute("UPDATE inventory_reservations SET status = 'consumed' WHERE order_id = $1 AND status = 'active'", &[&order_id])
                .map_err(|error| RuntimeError::new(format!("PostgreSQL reservation consume failed: {error}")))?;
            transaction.commit().map_err(|error| {
                RuntimeError::new(format!("PostgreSQL consume commit failed: {error}"))
            })?;
            Ok(count as usize)
        }
    }
}

fn database_record_payment_event(
    database: &DatabaseValue,
    event_id: &str,
    provider: &str,
    order_id: &str,
    event_type: &str,
    payload: &str,
) -> Result<bool, RuntimeError> {
    database_is_open(database)?;
    for (name, value) in [
        ("event id", event_id),
        ("provider", provider),
        ("order id", order_id),
        ("event type", event_type),
    ] {
        if value.is_empty() || value.len() > 256 || value.contains(['\r', '\n']) {
            return Err(RuntimeError::new(format!(
                "payment {name} must be a single line up to 256 characters"
            )));
        }
    }
    if payload.is_empty() || payload.len() > 1_048_576 {
        return Err(RuntimeError::new(
            "payment event payload must be between 1 and 1048576 characters",
        ));
    }
    match database.provider {
        DatabaseProvider::Sqlite => {
            let path = database_sqlite_path(database)?;
            let connection = SqliteConnection::open(&path).map_err(|error| {
                RuntimeError::new(format!("failed to open SQLite database `{path}`: {error}"))
            })?;
            let count = connection.execute(
                "INSERT OR IGNORE INTO payment_events (provider, event_id, order_id, event_type, received_at, payload_json) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                (provider, event_id, order_id, event_type, unix_time_ms() as i64, payload),
            ).map_err(|error| RuntimeError::new(format!("SQLite payment event record failed: {error}")))?;
            Ok(count == 1)
        }
        DatabaseProvider::Postgres => {
            let mut client = postgres_client(database)?;
            let count = client.execute(
                "INSERT INTO payment_events (provider, event_id, order_id, event_type, received_at, payload_json) VALUES ($1, $2, $3, $4, $5, $6) ON CONFLICT (provider, event_id) DO NOTHING",
                &[&provider, &event_id, &order_id, &event_type, &(unix_time_ms() as i64), &payload],
            ).map_err(|error| RuntimeError::new(format!("PostgreSQL payment event record failed: {error}")))?;
            Ok(count == 1)
        }
    }
}

fn validate_payment_event_fields(
    event_id: &str,
    provider: &str,
    order_id: &str,
    event_type: &str,
    payload: &str,
) -> Result<(), RuntimeError> {
    for (name, value) in [
        ("event id", event_id),
        ("provider", provider),
        ("order id", order_id),
        ("event type", event_type),
    ] {
        if value.is_empty() || value.len() > 256 || value.contains(['\r', '\n']) {
            return Err(RuntimeError::new(format!(
                "payment {name} must be a single line up to 256 characters"
            )));
        }
    }
    if payload.is_empty() || payload.len() > 1_048_576 {
        return Err(RuntimeError::new(
            "payment event payload must be between 1 and 1048576 characters",
        ));
    }
    Ok(())
}

fn database_finalize_payment(
    database: &DatabaseValue,
    event_id: &str,
    provider: &str,
    order_id: &str,
    event_type: &str,
    payload: &str,
) -> Result<bool, RuntimeError> {
    if event_type != "payment.paid" {
        return Err(RuntimeError::new(
            "payment finalization requires event type `payment.paid`",
        ));
    }
    database_is_open(database)?;
    validate_payment_event_fields(event_id, provider, order_id, event_type, payload)?;
    match database.provider {
        DatabaseProvider::Sqlite => {
            let path = database_sqlite_path(database)?;
            let mut connection = SqliteConnection::open(&path).map_err(|error| {
                RuntimeError::new(format!("failed to open SQLite database `{path}`: {error}"))
            })?;
            let transaction = connection.transaction().map_err(|error| {
                RuntimeError::new(format!("SQLite payment transaction failed: {error}"))
            })?;
            let inserted = transaction.execute("INSERT OR IGNORE INTO payment_events (provider, event_id, order_id, event_type, received_at, payload_json) VALUES (?1, ?2, ?3, ?4, ?5, ?6)", (provider, event_id, order_id, event_type, unix_time_ms() as i64, payload))
                .map_err(|error| RuntimeError::new(format!("SQLite payment event record failed: {error}")))?;
            if inserted == 0 {
                return Ok(false);
            }
            let transitioned = transaction.execute("UPDATE orders SET status = 'paid', updated_at = ?1 WHERE id = ?2 AND status = 'awaiting_payment' AND (payment_provider IS NULL OR payment_provider = ?3)", (unix_time_ms() as i64, order_id, provider))
                .map_err(|error| RuntimeError::new(format!("SQLite payment transition failed: {error}")))?;
            if transitioned == 0 {
                return Err(RuntimeError::new(
                    "payment event order is not awaiting payment",
                ));
            }
            transaction.execute("UPDATE inventory SET available_quantity = available_quantity - COALESCE((SELECT SUM(quantity) FROM inventory_reservations WHERE order_id = ?1 AND product_id = inventory.product_id AND status = 'active'), 0), reserved_quantity = reserved_quantity - COALESCE((SELECT SUM(quantity) FROM inventory_reservations WHERE order_id = ?1 AND product_id = inventory.product_id AND status = 'active'), 0), updated_at = ?2 WHERE product_id IN (SELECT product_id FROM inventory_reservations WHERE order_id = ?1 AND status = 'active')", (order_id, unix_time_ms() as i64))
                .map_err(|error| RuntimeError::new(format!("SQLite payment inventory consume failed: {error}")))?;
            transaction.execute("UPDATE inventory_reservations SET status = 'consumed' WHERE order_id = ?1 AND status = 'active'", [order_id])
                .map_err(|error| RuntimeError::new(format!("SQLite payment reservation consume failed: {error}")))?;
            transaction.commit().map_err(|error| {
                RuntimeError::new(format!("SQLite payment commit failed: {error}"))
            })?;
            Ok(true)
        }
        DatabaseProvider::Postgres => {
            let mut client = postgres_client(database)?;
            let mut transaction = client.transaction().map_err(|error| {
                RuntimeError::new(format!("PostgreSQL payment transaction failed: {error}"))
            })?;
            let inserted = transaction.execute("INSERT INTO payment_events (provider, event_id, order_id, event_type, received_at, payload_json) VALUES ($1, $2, $3, $4, $5, $6) ON CONFLICT (provider, event_id) DO NOTHING", &[&provider, &event_id, &order_id, &event_type, &(unix_time_ms() as i64), &payload])
                .map_err(|error| RuntimeError::new(format!("PostgreSQL payment event record failed: {error}")))?;
            if inserted == 0 {
                return Ok(false);
            }
            let transitioned = transaction.execute("UPDATE orders SET status = 'paid', updated_at = $1 WHERE id = $2 AND status = 'awaiting_payment' AND (payment_provider IS NULL OR payment_provider = $3)", &[&(unix_time_ms() as i64), &order_id, &provider])
                .map_err(|error| RuntimeError::new(format!("PostgreSQL payment transition failed: {error}")))?;
            if transitioned == 0 {
                return Err(RuntimeError::new(
                    "payment event order is not awaiting payment",
                ));
            }
            transaction.execute("UPDATE inventory i SET available_quantity = i.available_quantity - r.quantity, reserved_quantity = i.reserved_quantity - r.quantity, updated_at = $2 FROM (SELECT product_id, SUM(quantity) AS quantity FROM inventory_reservations WHERE order_id = $1 AND status = 'active' GROUP BY product_id) r WHERE i.product_id = r.product_id", &[&order_id, &(unix_time_ms() as i64)])
                .map_err(|error| RuntimeError::new(format!("PostgreSQL payment inventory consume failed: {error}")))?;
            transaction.execute("UPDATE inventory_reservations SET status = 'consumed' WHERE order_id = $1 AND status = 'active'", &[&order_id])
                .map_err(|error| RuntimeError::new(format!("PostgreSQL payment reservation consume failed: {error}")))?;
            transaction.commit().map_err(|error| {
                RuntimeError::new(format!("PostgreSQL payment commit failed: {error}"))
            })?;
            Ok(true)
        }
    }
}

fn database_finalize_refund(
    database: &DatabaseValue,
    event_id: &str,
    provider: &str,
    order_id: &str,
    event_type: &str,
    payload: &str,
) -> Result<bool, RuntimeError> {
    if event_type != "payment.refunded" {
        return Err(RuntimeError::new(
            "payment refund finalization requires event type `payment.refunded`",
        ));
    }
    database_is_open(database)?;
    validate_payment_event_fields(event_id, provider, order_id, event_type, payload)?;
    for (name, value) in [
        ("event id", event_id),
        ("provider", provider),
        ("order id", order_id),
    ] {
        if value.is_empty() || value.len() > 256 || value.contains(['\r', '\n']) {
            return Err(RuntimeError::new(format!(
                "payment {name} must be a single line up to 256 characters"
            )));
        }
    }
    if payload.is_empty() || payload.len() > 1_048_576 {
        return Err(RuntimeError::new(
            "payment event payload must be between 1 and 1048576 characters",
        ));
    }

    match database.provider {
        DatabaseProvider::Sqlite => {
            let path = database_sqlite_path(database)?;
            let mut connection = SqliteConnection::open(&path).map_err(|error| {
                RuntimeError::new(format!("failed to open SQLite database `{path}`: {error}"))
            })?;
            let transaction = connection.transaction().map_err(|error| {
                RuntimeError::new(format!("SQLite refund transaction failed: {error}"))
            })?;
            let inserted = transaction.execute(
                "INSERT OR IGNORE INTO payment_events (provider, event_id, order_id, event_type, received_at, payload_json) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                (provider, event_id, order_id, event_type, unix_time_ms() as i64, payload),
            ).map_err(|error| RuntimeError::new(format!("SQLite refund event record failed: {error}")))?;
            if inserted == 0 {
                return Ok(false);
            }
            let transitioned = transaction.execute(
                "UPDATE orders SET status = 'refunded', updated_at = ?1 WHERE id = ?2 AND status IN ('paid', 'fulfillment_pending', 'fulfilled') AND (payment_provider IS NULL OR payment_provider = ?3)",
                (unix_time_ms() as i64, order_id, provider),
            ).map_err(|error| RuntimeError::new(format!("SQLite refund transition failed: {error}")))?;
            if transitioned == 0 {
                return Err(RuntimeError::new(
                    "refund event order is not eligible for refund finalization",
                ));
            }
            transaction.commit().map_err(|error| {
                RuntimeError::new(format!("SQLite refund commit failed: {error}"))
            })?;
            Ok(true)
        }
        DatabaseProvider::Postgres => {
            let mut client = postgres_client(database)?;
            let mut transaction = client.transaction().map_err(|error| {
                RuntimeError::new(format!("PostgreSQL refund transaction failed: {error}"))
            })?;
            let inserted = transaction.execute(
                "INSERT INTO payment_events (provider, event_id, order_id, event_type, received_at, payload_json) VALUES ($1, $2, $3, $4, $5, $6) ON CONFLICT (provider, event_id) DO NOTHING",
                &[&provider, &event_id, &order_id, &event_type, &(unix_time_ms() as i64), &payload],
            ).map_err(|error| RuntimeError::new(format!("PostgreSQL refund event record failed: {error}")))?;
            if inserted == 0 {
                return Ok(false);
            }
            let transitioned = transaction.execute(
                "UPDATE orders SET status = 'refunded', updated_at = $1 WHERE id = $2 AND status IN ('paid', 'fulfillment_pending', 'fulfilled') AND (payment_provider IS NULL OR payment_provider = $3)",
                &[&(unix_time_ms() as i64), &order_id, &provider],
            ).map_err(|error| RuntimeError::new(format!("PostgreSQL refund transition failed: {error}")))?;
            if transitioned == 0 {
                return Err(RuntimeError::new(
                    "refund event order is not eligible for refund finalization",
                ));
            }
            transaction.commit().map_err(|error| {
                RuntimeError::new(format!("PostgreSQL refund commit failed: {error}"))
            })?;
            Ok(true)
        }
    }
}

fn database_release_expired_reservations(
    database: &DatabaseValue,
    now: i64,
) -> Result<usize, RuntimeError> {
    database_is_open(database)?;
    match database.provider {
        DatabaseProvider::Sqlite => {
            let path = database_sqlite_path(database)?;
            let mut connection = SqliteConnection::open(&path).map_err(|error| {
                RuntimeError::new(format!("failed to open SQLite database `{path}`: {error}"))
            })?;
            let transaction = connection.transaction().map_err(|error| {
                RuntimeError::new(format!("SQLite expiry transaction failed: {error}"))
            })?;
            let count: i64 = transaction.query_row("SELECT COUNT(*) FROM inventory_reservations WHERE status = 'active' AND expires_at <= ?1", [now], |row| row.get(0))
                .map_err(|error| RuntimeError::new(format!("SQLite expiry lookup failed: {error}")))?;
            if count == 0 {
                return Ok(0);
            }
            transaction.execute("UPDATE inventory SET reserved_quantity = reserved_quantity - COALESCE((SELECT SUM(quantity) FROM inventory_reservations WHERE product_id = inventory.product_id AND status = 'active' AND expires_at <= ?1), 0), updated_at = ?2 WHERE product_id IN (SELECT product_id FROM inventory_reservations WHERE status = 'active' AND expires_at <= ?1)", (now, unix_time_ms() as i64))
                .map_err(|error| RuntimeError::new(format!("SQLite expiry inventory release failed: {error}")))?;
            transaction.execute("UPDATE inventory_reservations SET status = 'released' WHERE status = 'active' AND expires_at <= ?1", [now])
                .map_err(|error| RuntimeError::new(format!("SQLite expiry release failed: {error}")))?;
            transaction.commit().map_err(|error| {
                RuntimeError::new(format!("SQLite expiry commit failed: {error}"))
            })?;
            Ok(count as usize)
        }
        DatabaseProvider::Postgres => {
            let mut client = postgres_client(database)?;
            let mut transaction = client.transaction().map_err(|error| {
                RuntimeError::new(format!("PostgreSQL expiry transaction failed: {error}"))
            })?;
            let count: i64 = transaction.query_one("SELECT COUNT(*) FROM inventory_reservations WHERE status = 'active' AND expires_at <= $1", &[&now])
                .map_err(|error| RuntimeError::new(format!("PostgreSQL expiry lookup failed: {error}")))?.get(0);
            if count == 0 {
                return Ok(0);
            }
            transaction.execute("UPDATE inventory i SET reserved_quantity = i.reserved_quantity - r.quantity, updated_at = $2 FROM (SELECT product_id, SUM(quantity) AS quantity FROM inventory_reservations WHERE status = 'active' AND expires_at <= $1 GROUP BY product_id) r WHERE i.product_id = r.product_id", &[&now, &(unix_time_ms() as i64)])
                .map_err(|error| RuntimeError::new(format!("PostgreSQL expiry inventory release failed: {error}")))?;
            transaction.execute("UPDATE inventory_reservations SET status = 'released' WHERE status = 'active' AND expires_at <= $1", &[&now])
                .map_err(|error| RuntimeError::new(format!("PostgreSQL expiry release failed: {error}")))?;
            transaction.commit().map_err(|error| {
                RuntimeError::new(format!("PostgreSQL expiry commit failed: {error}"))
            })?;
            Ok(count as usize)
        }
    }
}

fn database_is_open(database: &DatabaseValue) -> Result<(), RuntimeError> {
    if database.closed {
        Err(RuntimeError::new("database connection is closed"))
    } else {
        Ok(())
    }
}

fn database_parameters(source: &str) -> Result<Vec<JsonValue>, RuntimeError> {
    let value: JsonValue = serde_json::from_str(source).map_err(|error| {
        RuntimeError::new(format!("database parameters must be a JSON array: {error}"))
    })?;
    match value {
        JsonValue::Array(values) => Ok(values),
        _ => Err(RuntimeError::new(
            "database parameters must be a JSON array",
        )),
    }
}

fn sqlite_path(locator_path: &str) -> String {
    if locator_path.starts_with('/') {
        locator_path.to_string()
    } else {
        locator_path.to_string()
    }
}

fn database_sqlite_path(database: &DatabaseValue) -> Result<String, RuntimeError> {
    database
        .locator
        .strip_prefix("sqlite://")
        .map(sqlite_path)
        .ok_or_else(|| RuntimeError::new("invalid SQLite database locator"))
}

fn sqlite_values(parameters: &[JsonValue]) -> Result<Vec<SqliteValue>, RuntimeError> {
    parameters.iter().map(sqlite_value).collect()
}

fn sqlite_value(value: &JsonValue) -> Result<SqliteValue, RuntimeError> {
    match value {
        JsonValue::Null => Ok(SqliteValue::Null),
        JsonValue::Bool(value) => Ok(SqliteValue::Integer(i64::from(*value))),
        JsonValue::Number(value) => value
            .as_i64()
            .map(SqliteValue::Integer)
            .or_else(|| value.as_f64().map(SqliteValue::Real))
            .ok_or_else(|| RuntimeError::new("database number is out of range")),
        JsonValue::String(value) => Ok(SqliteValue::Text(value.clone())),
        _ => Err(RuntimeError::new(
            "database parameters support only null, boolean, number, and string values",
        )),
    }
}

fn sqlite_query(
    database: &DatabaseValue,
    sql: &str,
    parameters: &[JsonValue],
) -> Result<Vec<JsonValue>, RuntimeError> {
    let path = database_sqlite_path(database)?;
    let connection = SqliteConnection::open(&path).map_err(|error| {
        RuntimeError::new(format!("failed to open SQLite database `{path}`: {error}"))
    })?;
    let values = sqlite_values(parameters)?;
    let mut statement = connection
        .prepare(sql)
        .map_err(|error| RuntimeError::new(format!("SQLite query failed: {error}")))?;
    let column_names = statement
        .column_names()
        .into_iter()
        .map(str::to_string)
        .collect::<Vec<_>>();
    let mut rows = statement
        .query(params_from_iter(values))
        .map_err(|error| RuntimeError::new(format!("SQLite query failed: {error}")))?;
    let mut output = Vec::new();
    while let Some(row) = rows
        .next()
        .map_err(|error| RuntimeError::new(format!("SQLite row read failed: {error}")))?
    {
        let mut object = JsonMap::new();
        for (index, name) in column_names.iter().enumerate() {
            let value = row.get_ref(index).map_err(|error| {
                RuntimeError::new(format!("SQLite column read failed: {error}"))
            })?;
            object.insert(name.clone(), sqlite_json_value(value));
        }
        output.push(JsonValue::Object(object));
    }
    Ok(output)
}

fn sqlite_json_value(value: ValueRef<'_>) -> JsonValue {
    match value {
        ValueRef::Null => JsonValue::Null,
        ValueRef::Integer(value) => JsonValue::from(value),
        ValueRef::Real(value) => JsonValue::from(value),
        ValueRef::Text(value) => JsonValue::String(String::from_utf8_lossy(value).to_string()),
        ValueRef::Blob(value) => JsonValue::String(format!("base64:{}", encode_base64(value))),
    }
}

fn postgres_client(database: &DatabaseValue) -> Result<PostgresClient, RuntimeError> {
    PostgresClient::connect(&database.locator, NoTls)
        .map_err(|error| RuntimeError::new(format!("failed to connect to PostgreSQL: {error}")))
}

fn postgres_values(parameters: &[JsonValue]) -> Result<Vec<Box<dyn ToSql + Sync>>, RuntimeError> {
    parameters
        .iter()
        .map(|value| match value {
            JsonValue::Null => Ok(Box::new(Option::<String>::None) as Box<dyn ToSql + Sync>),
            JsonValue::Bool(value) => Ok(Box::new(*value) as Box<dyn ToSql + Sync>),
            JsonValue::Number(value) => value
                .as_i64()
                .map(|value| Box::new(value) as Box<dyn ToSql + Sync>)
                .or_else(|| {
                    value
                        .as_f64()
                        .map(|value| Box::new(value) as Box<dyn ToSql + Sync>)
                })
                .ok_or_else(|| RuntimeError::new("database number is out of range")),
            JsonValue::String(value) => Ok(Box::new(value.clone()) as Box<dyn ToSql + Sync>),
            _ => Err(RuntimeError::new(
                "database parameters support only null, boolean, number, and string values",
            )),
        })
        .collect()
}

fn postgres_references(values: &[Box<dyn ToSql + Sync>]) -> Vec<&(dyn ToSql + Sync)> {
    values.iter().map(|value| value.as_ref()).collect()
}

fn postgres_query(
    database: &DatabaseValue,
    sql: &str,
    parameters: &[JsonValue],
) -> Result<Vec<JsonValue>, RuntimeError> {
    let mut client = postgres_client(database)?;
    let values = postgres_values(parameters)?;
    let params = postgres_references(&values);
    let sql = postgres_parameter_sql(sql)?;
    let rows = client
        .query(&sql, &params)
        .map_err(|error| RuntimeError::new(format!("PostgreSQL query failed: {error}")))?;
    rows.iter().map(postgres_json_row).collect()
}

fn postgres_parameter_sql(sql: &str) -> Result<String, RuntimeError> {
    let bytes = sql.as_bytes();
    let mut output = String::with_capacity(sql.len());
    let mut index = 0;
    let mut state = "normal";

    while index < bytes.len() {
        let byte = bytes[index];
        match state {
            "single" => {
                output.push(byte as char);
                if byte == b'\'' {
                    if bytes.get(index + 1) == Some(&b'\'') {
                        output.push('\'');
                        index += 1;
                    } else {
                        state = "normal";
                    }
                }
                index += 1;
            }
            "double" => {
                output.push(byte as char);
                if byte == b'"' {
                    if bytes.get(index + 1) == Some(&b'"') {
                        output.push('"');
                        index += 1;
                    } else {
                        state = "normal";
                    }
                }
                index += 1;
            }
            "line_comment" => {
                output.push(byte as char);
                if byte == b'\n' {
                    state = "normal";
                }
                index += 1;
            }
            "block_comment" => {
                output.push(byte as char);
                if byte == b'*' && bytes.get(index + 1) == Some(&b'/') {
                    output.push('/');
                    index += 1;
                    state = "normal";
                }
                index += 1;
            }
            _ => match byte {
                b'\'' => {
                    output.push('\'');
                    state = "single";
                    index += 1;
                }
                b'"' => {
                    output.push('"');
                    state = "double";
                    index += 1;
                }
                b'-' if bytes.get(index + 1) == Some(&b'-') => {
                    output.push_str("--");
                    index += 2;
                    state = "line_comment";
                }
                b'/' if bytes.get(index + 1) == Some(&b'*') => {
                    output.push_str("/*");
                    index += 2;
                    state = "block_comment";
                }
                b'?' => {
                    let start = index + 1;
                    let mut end = start;
                    while bytes.get(end).is_some_and(u8::is_ascii_digit) {
                        end += 1;
                    }
                    if start == end {
                        return Err(RuntimeError::new(
                            "PostgreSQL bind placeholders must use numbered `?1` syntax",
                        ));
                    }
                    output.push('$');
                    output.push_str(&sql[start..end]);
                    index = end;
                }
                _ => {
                    output.push(byte as char);
                    index += 1;
                }
            },
        }
    }

    Ok(output)
}

fn postgres_json_row(row: &postgres::Row) -> Result<JsonValue, RuntimeError> {
    let mut object = JsonMap::new();
    for (index, column) in row.columns().iter().enumerate() {
        object.insert(
            column.name().to_string(),
            postgres_json_value(row, index, column.type_())?,
        );
    }
    Ok(JsonValue::Object(object))
}

fn postgres_json_value(
    row: &postgres::Row,
    index: usize,
    kind: &Type,
) -> Result<JsonValue, RuntimeError> {
    if *kind == Type::BOOL {
        return row
            .try_get::<usize, bool>(index)
            .map(JsonValue::from)
            .map_err(postgres_value_error);
    }
    if *kind == Type::INT2 {
        return row
            .try_get::<usize, i16>(index)
            .map(JsonValue::from)
            .map_err(postgres_value_error);
    }
    if *kind == Type::INT4 {
        return row
            .try_get::<usize, i32>(index)
            .map(JsonValue::from)
            .map_err(postgres_value_error);
    }
    if *kind == Type::INT8 {
        return row
            .try_get::<usize, i64>(index)
            .map(JsonValue::from)
            .map_err(postgres_value_error);
    }
    if *kind == Type::FLOAT4 {
        return row
            .try_get::<usize, f32>(index)
            .map(JsonValue::from)
            .map_err(postgres_value_error);
    }
    if *kind == Type::FLOAT8 {
        return row
            .try_get::<usize, f64>(index)
            .map(JsonValue::from)
            .map_err(postgres_value_error);
    }
    if *kind == Type::BYTEA {
        return row
            .try_get::<usize, Vec<u8>>(index)
            .map(|value| JsonValue::String(format!("base64:{}", encode_base64(&value))))
            .map_err(postgres_value_error);
    }
    row.try_get::<usize, String>(index)
        .map(JsonValue::String)
        .map_err(|_| {
            RuntimeError::new(format!(
                "PostgreSQL result column {} has unsupported type `{kind}`",
                index + 1
            ))
        })
}

fn postgres_value_error(error: postgres::Error) -> RuntimeError {
    RuntimeError::new(format!("PostgreSQL column read failed: {error}"))
}

fn peer_json(peer: &PeerValue) -> String {
    format!(
        r#"{{"name":"{}","address":"{}","createdAt":{},"updatedAt":{},"healthy":{},"lastStatus":{},"lastError":"{}","lastHealthAt":{}}}"#,
        escape_json_string(&peer.name),
        escape_json_string(&peer.address),
        peer.created_at,
        peer.updated_at,
        peer.healthy,
        peer.last_status,
        escape_json_string(&peer.last_error),
        peer.last_health_at
    )
}

fn peer_registry_json(peers: &HashMap<String, PeerValue>) -> String {
    let mut peers = peers.values().cloned().collect::<Vec<_>>();
    peers.sort_by(|left, right| {
        left.name
            .cmp(&right.name)
            .then_with(|| left.address.cmp(&right.address))
    });
    let body = peers.iter().map(peer_json).collect::<Vec<_>>().join(",");
    format!("[{body}]")
}

fn job_status_json(job: &JobValue) -> String {
    format!(
        r#"{{"id":{},"name":"{}","status":"{}","progress":{},"stage":"{}","result":"{}","createdAt":{},"updatedAt":{}}}"#,
        job.id,
        escape_json_string(&job.name),
        job_status_name(&job.status),
        job.progress,
        escape_json_string(&job.stage),
        escape_json_string(job.result.as_deref().unwrap_or_default()),
        job.created_at,
        job.updated_at
    )
}

fn job_event_json(job: &JobValue) -> String {
    let result = job
        .result
        .as_deref()
        .map(compact_job_event_result)
        .unwrap_or_default();
    format!(
        r#"{{"id":{},"name":"{}","status":"{}","progress":{},"stage":"{}","result":"{}","createdAt":{},"updatedAt":{}}}"#,
        job.id,
        escape_json_string(&job.name),
        job_status_name(&job.status),
        job.progress,
        escape_json_string(&job.stage),
        escape_json_string(&result),
        job.created_at,
        job.updated_at
    )
}

fn compact_job_event_result(result: &str) -> String {
    let Some(url) = extract_json_string_field(result, "url") else {
        return result.to_string();
    };
    let path = extract_json_string_field(result, "path").unwrap_or_default();
    let mime = extract_json_string_field(result, "mime").unwrap_or_default();
    format!(
        r#"{{"url":"{}","path":"{}","mime":"{}"}}"#,
        escape_json_string(&url),
        escape_json_string(&path),
        escape_json_string(&mime)
    )
}

fn job_list_json(
    status_filter: Option<JobStatus>,
    requested_limit: usize,
    max_limit: usize,
) -> Result<String, RuntimeError> {
    let limit = requested_limit.min(max_limit).max(1);
    let mut jobs = load_all_jobs()?;
    jobs.sort_by(|left, right| {
        right
            .updated_at
            .cmp(&left.updated_at)
            .then_with(|| right.id.cmp(&left.id))
    });
    let body = jobs
        .into_iter()
        .filter(|job| {
            status_filter
                .as_ref()
                .map(|status| &job.status == status)
                .unwrap_or(true)
        })
        .take(limit)
        .map(|job| job_status_json(&job))
        .collect::<Vec<_>>()
        .join(",");
    Ok(format!("[{body}]"))
}

fn job_summary_json() -> Result<String, RuntimeError> {
    let jobs = load_all_jobs()?;
    let mut pending = 0usize;
    let mut running = 0usize;
    let mut complete = 0usize;
    let mut failed = 0usize;
    let mut canceled = 0usize;

    for job in jobs {
        match job.status {
            JobStatus::Pending => pending += 1,
            JobStatus::Running => running += 1,
            JobStatus::Complete => complete += 1,
            JobStatus::Failed => failed += 1,
            JobStatus::Canceled => canceled += 1,
        }
    }

    let total = pending + running + complete + failed + canceled;
    Ok(format!(
        r#"{{"total":{total},"pending":{pending},"running":{running},"complete":{complete},"failed":{failed},"canceled":{canceled}}}"#
    ))
}

fn request_error_response(message: &str) -> ResponseValue {
    if message == "request body too large" {
        payload_too_large_response()
    } else {
        bad_request_response(message)
    }
}

fn bad_request_response(message: &str) -> ResponseValue {
    error_response(400, message)
}

fn payload_too_large_response() -> ResponseValue {
    error_response(413, "request body too large")
}

fn error_response(status: u16, message: &str) -> ResponseValue {
    ResponseValue {
        status,
        content_type: "application/json".to_string(),
        body: ResponseBody::Text(format!(r#"{{"error":"{}"}}"#, escape_json_string(message))),
    }
}

fn response_body_len(response: &ResponseValue) -> usize {
    match &response.body {
        ResponseBody::Text(body) => body.len(),
        ResponseBody::Binary(bytes) => bytes.len(),
        ResponseBody::Redirect(_) => 0,
        ResponseBody::Cookie { body, .. } => response_body_len(&ResponseValue {
            status: response.status,
            content_type: response.content_type.clone(),
            body: *body.clone(),
        }),
        ResponseBody::OllamaStream(_) => 0,
        ResponseBody::JobEventStream(_) => 0,
    }
}

fn structured_request_log(method: &str, path: &str, status: u16, bytes: usize) -> String {
    let path = path.split('?').next().unwrap_or(path);
    format!(
        r#"{{"event":"http_request","method":"{}","path":"{}","status":{},"bytes":{}}}"#,
        escape_json_string(method),
        escape_json_string(path),
        status,
        bytes
    )
}

fn response_text(response: &ResponseValue) -> Result<String, RuntimeError> {
    match &response.body {
        ResponseBody::Text(body) => Ok(body.clone()),
        ResponseBody::Binary(_) => Err(RuntimeError::new(
            "binary responses cannot be printed with `send`",
        )),
        ResponseBody::Redirect(_) => Err(RuntimeError::new(
            "redirect responses cannot be printed with `send`",
        )),
        ResponseBody::Cookie { body, .. } => response_text(&ResponseValue {
            status: response.status,
            content_type: response.content_type.clone(),
            body: *body.clone(),
        }),
        ResponseBody::OllamaStream(_) => Err(RuntimeError::new(
            "streaming responses cannot be printed with `send`",
        )),
        ResponseBody::JobEventStream(_) => Err(RuntimeError::new(
            "job event streams cannot be printed with `send`",
        )),
    }
}

fn write_http_response(
    stream: &mut TcpStream,
    response: ResponseValue,
) -> Result<(), RuntimeError> {
    let status_text = status_text(response.status);
    let mut body = response.body;
    let mut cookies = Vec::new();
    while let ResponseBody::Cookie {
        body: nested,
        set_cookie,
    } = body
    {
        cookies.push(set_cookie);
        body = *nested;
    }
    let cookie_headers = cookies
        .iter()
        .map(|cookie| format!("Set-Cookie: {cookie}\r\n"))
        .collect::<String>();
    match body {
        ResponseBody::Text(body) => {
            let bytes = body.as_bytes();
            let header = format!(
                "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\n{}{}Connection: close\r\n\r\n",
                response.status,
                status_text,
                response.content_type,
                bytes.len(),
                HTTP_RESPONSE_SECURITY_HEADERS,
                cookie_headers
            );
            stream
                .write_all(header.as_bytes())
                .and_then(|_| stream.write_all(bytes))
                .map_err(|error| RuntimeError::new(format!("failed to write response: {error}")))
        }
        ResponseBody::Binary(bytes) => {
            let header = format!(
                "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\n{}{}Connection: close\r\n\r\n",
                response.status,
                status_text,
                response.content_type,
                bytes.len(),
                HTTP_RESPONSE_SECURITY_HEADERS,
                cookie_headers
            );
            stream
                .write_all(header.as_bytes())
                .and_then(|_| stream.write_all(&bytes))
                .map_err(|error| RuntimeError::new(format!("failed to write response: {error}")))
        }
        ResponseBody::Redirect(target) => {
            let header = format!(
                "HTTP/1.1 {} {}\r\nLocation: {}\r\nContent-Type: {}\r\nContent-Length: 0\r\n{}{}Connection: close\r\n\r\n",
                response.status,
                status_text,
                target,
                response.content_type,
                HTTP_RESPONSE_SECURITY_HEADERS,
                cookie_headers
            );
            stream.write_all(header.as_bytes()).map_err(|error| {
                RuntimeError::new(format!("failed to write redirect response: {error}"))
            })
        }
        ResponseBody::OllamaStream(model_stream) => {
            let header = format!(
                "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nCache-Control: no-cache\r\n{}{}Connection: close\r\n\r\n",
                response.status,
                status_text,
                response.content_type,
                HTTP_RESPONSE_SECURITY_HEADERS,
                cookie_headers
            );
            stream
                .write_all(header.as_bytes())
                .map_err(|error| RuntimeError::new(format!("failed to write response: {error}")))?;
            stream_ollama_completion(&model_stream, stream)
        }
        ResponseBody::JobEventStream(job_stream) => {
            let header = format!(
                "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nCache-Control: no-cache\r\n{}{}Connection: close\r\n\r\n",
                response.status,
                status_text,
                response.content_type,
                HTTP_RESPONSE_SECURITY_HEADERS,
                cookie_headers
            );
            stream
                .write_all(header.as_bytes())
                .map_err(|error| RuntimeError::new(format!("failed to write response: {error}")))?;
            stream_job_events(&job_stream, stream)
        }
        ResponseBody::Cookie { .. } => {
            unreachable!("cookie responses are unwrapped before writing")
        }
    }
}

fn stream_job_events(
    job_stream: &JobEventStreamValue,
    stream: &mut TcpStream,
) -> Result<(), RuntimeError> {
    let started = Instant::now();
    let timeout = Duration::from_millis(job_stream.timeout_ms as u64);
    let heartbeat = Duration::from_millis(job_stream.heartbeat_ms as u64);
    let mut last_heartbeat = Instant::now();
    let mut last = String::new();

    loop {
        let snapshot = match load_job(job_stream.id)? {
            Some(job) => job_event_json(&job),
            None => format!(r#"{{"error":"unknown job `{}`"}}"#, job_stream.id),
        };

        if snapshot != last {
            if !write_job_event_line(stream, &snapshot)? {
                return Ok(());
            }
            last = snapshot.clone();
            last_heartbeat = Instant::now();
        }

        if load_job(job_stream.id)?
            .map(|job| job_is_terminal(&job.status))
            .unwrap_or(true)
        {
            return Ok(());
        }

        if started.elapsed() >= timeout {
            return Ok(());
        }

        if last_heartbeat.elapsed() >= heartbeat {
            // Repeat the complete status shape so simple NDJSON consumers can render every line.
            if !write_job_event_line(stream, &last)? {
                return Ok(());
            }
            last_heartbeat = Instant::now();
        }

        thread::sleep(Duration::from_millis(100));
    }
}

fn write_job_event_line(stream: &mut TcpStream, line: &str) -> Result<bool, RuntimeError> {
    match stream
        .write_all(line.as_bytes())
        .and_then(|_| stream.write_all(b"\n"))
    {
        Ok(()) => Ok(true),
        Err(error)
            if matches!(
                error.kind(),
                std::io::ErrorKind::BrokenPipe
                    | std::io::ErrorKind::ConnectionAborted
                    | std::io::ErrorKind::ConnectionReset
            ) =>
        {
            Ok(false)
        }
        Err(error) => Err(RuntimeError::new(format!(
            "failed to write job event stream: {error}"
        ))),
    }
}

fn status_text(status: u16) -> &'static str {
    match status {
        200 => "OK",
        303 => "See Other",
        400 => "Bad Request",
        413 => "Payload Too Large",
        429 => "Too Many Requests",
        404 => "Not Found",
        501 => "Not Implemented",
        500 => "Internal Server Error",
        _ => "OK",
    }
}

fn validate_redirect_target(target: &str) -> Result<(), RuntimeError> {
    if target.starts_with('/') && !target.starts_with("//") && !target.contains(['\r', '\n']) {
        Ok(())
    } else {
        Err(RuntimeError::new(
            "redirect target must be a local absolute path without line breaks",
        ))
    }
}

fn normalize_payment_checkout_origin(origin: &str) -> Result<String, RuntimeError> {
    let origin = origin.strip_suffix('/').unwrap_or(origin);
    let Some(authority) = origin.strip_prefix("https://") else {
        return Err(RuntimeError::new(
            "payment.checkout_origin must be an HTTPS origin",
        ));
    };
    if authority.is_empty()
        || authority.contains(['/', '?', '#', '@', '\\', '\r', '\n'])
        || authority.bytes().any(|byte| byte.is_ascii_whitespace())
    {
        return Err(RuntimeError::new(
            "payment.checkout_origin must contain only an HTTPS authority",
        ));
    }
    Ok(origin.to_string())
}

fn normalize_payment_provider_api_url(url: &str) -> Result<String, RuntimeError> {
    if url.contains(['\r', '\n']) || url.bytes().any(|byte| byte.is_ascii_whitespace()) {
        return Err(RuntimeError::new(
            "payment.provider_api_url must not contain whitespace or line breaks",
        ));
    }
    let Some(rest) = url.strip_prefix("https://") else {
        return Err(RuntimeError::new("payment.provider_api_url must use HTTPS"));
    };
    let Some((authority, path)) = rest.split_once('/') else {
        return Err(RuntimeError::new(
            "payment.provider_api_url must include a provider API path",
        ));
    };
    if authority.is_empty()
        || authority.contains(['@', '?', '#'])
        || path.is_empty()
        || path.contains(['?', '#'])
    {
        return Err(RuntimeError::new(
            "payment.provider_api_url must contain an HTTPS authority and fixed path",
        ));
    }
    Ok(url.to_string())
}

fn is_valid_http_header_value(value: &str) -> bool {
    !value.is_empty()
        && !value.contains(['\r', '\n'])
        && value
            .bytes()
            .all(|byte| byte.is_ascii_graphic() || byte == b' ')
}

fn checkout_request_body(
    order_id: &str,
    amount: i64,
    success_path: &str,
    cancel_path: &str,
) -> Result<String, RuntimeError> {
    if order_id.is_empty() || order_id.len() > 128 || order_id.contains(['\r', '\n']) {
        return Err(RuntimeError::new(
            "payment checkout order id must be a single line up to 128 characters",
        ));
    }
    if amount <= 0 {
        return Err(RuntimeError::new(
            "payment checkout amount must be greater than zero",
        ));
    }
    validate_redirect_target(success_path)?;
    validate_redirect_target(cancel_path)?;
    bounded_json_encode(&serde_json::json!({
        "orderId": order_id,
        "amount": amount,
        "successPath": success_path,
        "cancelPath": cancel_path,
    }))
}

fn validate_payment_checkout_target(target: &str, origin: &str) -> Result<(), RuntimeError> {
    if target.contains(['\r', '\n']) || target.bytes().any(|byte| byte.is_ascii_whitespace()) {
        return Err(RuntimeError::new(
            "payment checkout target must not contain whitespace or line breaks",
        ));
    }
    if target == origin
        || target
            .strip_prefix(origin)
            .is_some_and(|rest| rest.starts_with('/'))
    {
        Ok(())
    } else {
        Err(RuntimeError::new(
            "payment checkout target must use the configured checkout origin",
        ))
    }
}

fn secure_session_cookie(name: &str, value: &str) -> Result<String, RuntimeError> {
    if name.is_empty()
        || !name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
    {
        return Err(RuntimeError::new(
            "cookie name must contain only letters, numbers, `_`, or `-`",
        ));
    }
    if value.is_empty()
        || !value.bytes().all(|byte| {
            byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_' || byte == b'.'
        })
    {
        return Err(RuntimeError::new(
            "cookie value must contain only letters, numbers, `.`, `_`, or `-`",
        ));
    }
    Ok(format!(
        "{name}={value}; Path=/; HttpOnly; Secure; SameSite=Lax"
    ))
}

fn issue_session_token(secret: &str, subject: &str, ttl_ms: u64) -> Result<String, RuntimeError> {
    issue_session_token_with_role(secret, subject, "", ttl_ms)
}

fn issue_session_token_with_role(
    secret: &str,
    subject: &str,
    role: &str,
    ttl_ms: u64,
) -> Result<String, RuntimeError> {
    if subject.is_empty() || subject.len() > 256 {
        return Err(RuntimeError::new(
            "session subject must be between 1 and 256 characters",
        ));
    }
    let mut nonce = [0u8; 24];
    rand::rng().fill_bytes(&mut nonce);
    if !role.is_empty() && !valid_session_role(role) {
        return Err(RuntimeError::new(
            "session role must contain lowercase letters, numbers, or `-`",
        ));
    }
    let payload = serde_json::json!({"subject": subject, "role": role, "expiresAt": unix_time_ms().saturating_add(ttl_ms), "nonce": base64_url_encode(&nonce)}).to_string();
    let encoded = base64_url_encode(payload.as_bytes());
    Ok(format!(
        "{encoded}.{}",
        base64_url_encode(&session_signature(secret, encoded.as_bytes())?)
    ))
}

fn new_identifier() -> String {
    let mut bytes = [0u8; 16];
    rand::rng().fill_bytes(&mut bytes);
    hex_encode(&bytes)
}

fn session_subject(secret: &str, token: &str) -> Result<String, RuntimeError> {
    let (payload, signature) = token
        .split_once('.')
        .ok_or_else(|| RuntimeError::new("invalid session token"))?;
    let signature = base64_url_decode(signature)?;
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes())
        .map_err(|_| RuntimeError::new("invalid session secret"))?;
    mac.update(payload.as_bytes());
    mac.verify_slice(&signature)
        .map_err(|_| RuntimeError::new("invalid session token signature"))?;
    let value: JsonValue = serde_json::from_slice(&base64_url_decode(payload)?)
        .map_err(|_| RuntimeError::new("invalid session token payload"))?;
    let subject = value
        .get("subject")
        .and_then(JsonValue::as_str)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| RuntimeError::new("invalid session token subject"))?;
    let expiry = value
        .get("expiresAt")
        .and_then(JsonValue::as_u64)
        .ok_or_else(|| RuntimeError::new("invalid session token expiry"))?;
    if expiry <= unix_time_ms() {
        return Err(RuntimeError::new("session token expired"));
    }
    Ok(subject.to_string())
}

fn session_role(secret: &str, token: &str) -> Result<String, RuntimeError> {
    session_subject(secret, token)?;
    let (payload, _) = token
        .split_once('.')
        .ok_or_else(|| RuntimeError::new("invalid session token"))?;
    let value: JsonValue = serde_json::from_slice(&base64_url_decode(payload)?)
        .map_err(|_| RuntimeError::new("invalid session token payload"))?;
    Ok(value
        .get("role")
        .and_then(JsonValue::as_str)
        .unwrap_or_default()
        .to_string())
}

fn session_has_role(secret: &str, token: &str, required_role: &str) -> bool {
    valid_session_role(required_role)
        && session_role(secret, token)
            .map(|role| role == required_role)
            .unwrap_or(false)
}

fn valid_session_role(role: &str) -> bool {
    !role.is_empty()
        && role.len() <= 64
        && role
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

fn session_signature(secret: &str, payload: &[u8]) -> Result<Vec<u8>, RuntimeError> {
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes())
        .map_err(|_| RuntimeError::new("invalid session secret"))?;
    mac.update(payload);
    Ok(mac.finalize().into_bytes().to_vec())
}

fn verify_webhook_signature(secret: &str, payload: &str, signature: &str) -> bool {
    let Ok(signature) = base64_url_decode(signature) else {
        return false;
    };
    let Ok(mut mac) = Hmac::<Sha256>::new_from_slice(secret.as_bytes()) else {
        return false;
    };
    mac.update(payload.as_bytes());
    mac.verify_slice(&signature).is_ok()
}

fn verify_webhook_signature_at(
    secret: &str,
    payload: &str,
    signature: &str,
    timestamp: i64,
    now: u64,
    tolerance_ms: i64,
) -> bool {
    if timestamp < 0 || tolerance_ms < 0 || timestamp.abs_diff(now as i64) > tolerance_ms as u64 {
        return false;
    }
    verify_webhook_signature(secret, payload, signature)
}

fn issue_csrf_token(secret: &str, session: &str, ttl_ms: u64) -> Result<String, RuntimeError> {
    session_subject(secret, session)?;
    let mut nonce = [0u8; 24];
    rand::rng().fill_bytes(&mut nonce);
    let payload = serde_json::json!({"session": session, "expiresAt": unix_time_ms().saturating_add(ttl_ms), "nonce": base64_url_encode(&nonce)}).to_string();
    let encoded = base64_url_encode(payload.as_bytes());
    Ok(format!(
        "{encoded}.{}",
        base64_url_encode(&session_signature(secret, encoded.as_bytes())?)
    ))
}

fn validate_csrf_token(secret: &str, session: &str, token: &str) -> bool {
    if session_subject(secret, session).is_err() {
        return false;
    }
    let Some((payload, signature)) = token.split_once('.') else {
        return false;
    };
    let Ok(signature) = base64_url_decode(signature) else {
        return false;
    };
    let Ok(mut mac) = Hmac::<Sha256>::new_from_slice(secret.as_bytes()) else {
        return false;
    };
    mac.update(payload.as_bytes());
    if mac.verify_slice(&signature).is_err() {
        return false;
    }
    let Ok(value) = base64_url_decode(payload).and_then(|payload| {
        serde_json::from_slice::<JsonValue>(&payload)
            .map_err(|_| RuntimeError::new("invalid csrf token payload"))
    }) else {
        return false;
    };
    value.get("session").and_then(JsonValue::as_str) == Some(session)
        && value
            .get("expiresAt")
            .and_then(JsonValue::as_u64)
            .is_some_and(|expiry| expiry > unix_time_ms())
}

fn record_audit_event(actor: &str, action: &str, target: &str) -> Result<(), RuntimeError> {
    for (name, value) in [("actor", actor), ("action", action), ("target", target)] {
        if value.is_empty() || value.len() > 256 || value.contains(['\r', '\n']) {
            return Err(RuntimeError::new(format!(
                "audit {name} must be a single line up to 256 characters"
            )));
        }
    }
    fs::create_dir_all(AUDIT_ROOT)
        .map_err(|error| RuntimeError::new(format!("failed to create audit directory: {error}")))?;
    let event = format!(
        r#"{{"at":{},"actor":"{}","action":"{}","target":"{}"}}\n"#,
        unix_time_ms(),
        escape_json_string(actor),
        escape_json_string(action),
        escape_json_string(target),
    );
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(format!("{AUDIT_ROOT}/events.ndjson"))
        .map_err(|error| RuntimeError::new(format!("failed to open audit log: {error}")))?;
    file.write_all(event.as_bytes())
        .map_err(|error| RuntimeError::new(format!("failed to write audit event: {error}")))
}

fn base64_url_encode(input: &[u8]) -> String {
    encode_base64(input)
        .trim_end_matches('=')
        .replace('+', "-")
        .replace('/', "_")
}

fn base64_url_decode(input: &str) -> Result<Vec<u8>, RuntimeError> {
    if !input
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
    {
        return Err(RuntimeError::new("invalid session token encoding"));
    }
    let mut encoded = input.replace('-', "+").replace('_', "/");
    while !encoded.len().is_multiple_of(4) {
        encoded.push('=');
    }
    decode_base64(&encoded)
}

fn unix_time_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

fn setting_usize(settings: &HashMap<String, String>, key: &str, default: usize) -> usize {
    settings
        .get(key)
        .and_then(|value| value.parse::<usize>().ok())
        .filter(|value| *value > 0)
        .unwrap_or(default)
}

fn is_valid_outbound_address(address: &str) -> bool {
    if address.is_empty() || address.len() > 253 || address.trim() != address {
        return false;
    }
    let Some((host, port)) = address.rsplit_once(':') else {
        return false;
    };
    if host.is_empty()
        || host.contains(['/', '@', '?', '#', '[', ']', '\\'])
        || !host
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-'))
    {
        return false;
    }
    matches!(port.parse::<u16>(), Ok(value) if value > 0)
}

fn validate_peer_name(name: &str) -> Result<(), RuntimeError> {
    if name.is_empty()
        || name.len() > 128
        || !name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
    {
        return Err(RuntimeError::new(
            "service name must contain 1 to 128 ASCII letters, numbers, dots, underscores, or hyphens",
        ));
    }
    Ok(())
}

fn validate_peer_address(address: &str) -> Result<(), RuntimeError> {
    if !is_valid_outbound_address(address) {
        return Err(RuntimeError::new(
            "service address must be an exact host:port without a scheme, path, or credentials",
        ));
    }
    Ok(())
}

fn validate_outbound_http_path(path: &str) -> Result<(), RuntimeError> {
    if path.is_empty()
        || !path.starts_with('/')
        || path.len() > 8 * 1024
        || path.contains(['\r', '\n'])
        || path.bytes().any(|byte| byte.is_ascii_whitespace())
    {
        return Err(RuntimeError::new(
            "outbound HTTP path must be a relative absolute path without whitespace or line breaks",
        ));
    }
    Ok(())
}

fn startup_model_names(setting: &str, settings: &HashMap<String, String>) -> Vec<String> {
    let trimmed = setting.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("false") {
        return Vec::new();
    }

    if trimmed.eq_ignore_ascii_case("true") || trimmed.eq_ignore_ascii_case("all") {
        let mut names = settings
            .iter()
            .filter_map(|(key, dependency)| {
                let name = key.strip_prefix("model.")?;
                is_supported_model_dependency(dependency).then_some(name.to_string())
            })
            .collect::<Vec<_>>();
        names.sort();
        names.dedup();
        return names;
    }

    let mut names = trimmed
        .split(',')
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(str::to_string)
        .collect::<Vec<_>>();
    names.sort();
    names.dedup();
    names
}

fn is_supported_model_dependency(dependency: &str) -> bool {
    dependency.starts_with("ollama://")
        || dependency.starts_with("embedding://ollama/")
        || dependency.starts_with("diffusion://")
}

#[derive(Debug)]
struct HttpClientResponse {
    status: u16,
    body: String,
}

fn http_post(
    address: &str,
    path: &str,
    content_type: &str,
    body: &[u8],
) -> Result<HttpClientResponse, RuntimeError> {
    if body.len() > MAX_OUTBOUND_HTTP_BODY_BYTES {
        return Err(RuntimeError::new(format!(
            "outbound HTTP body exceeds {MAX_OUTBOUND_HTTP_BODY_BYTES} bytes"
        )));
    }
    let mut stream = open_outbound_http_stream(address, path)?;
    let request = format!(
        "POST {path} HTTP/1.1\r\nHost: {address}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );

    stream
        .write_all(request.as_bytes())
        .and_then(|_| stream.write_all(body))
        .map_err(|error| RuntimeError::new(format!("failed to send request: {error}")))?;

    read_outbound_http_response(&mut stream)
}

fn model_retry_attempts(settings: &HashMap<String, String>) -> usize {
    setting_usize(settings, "model.retry_attempts", MODEL_RETRY_ATTEMPTS)
        .min(MAX_MODEL_RETRY_ATTEMPTS)
}

fn ollama_post_with_retry(
    address: &str,
    path: &str,
    body: &[u8],
    retry_attempts: usize,
) -> Result<HttpClientResponse, RuntimeError> {
    let attempts = retry_attempts.min(MAX_MODEL_RETRY_ATTEMPTS);
    for attempt in 0..=attempts {
        match http_post(address, path, "application/json", body) {
            Ok(response)
                if !is_retryable_model_response(response.status) || attempt == attempts =>
            {
                return Ok(response);
            }
            Ok(_) => thread::sleep(Duration::from_millis(MODEL_RETRY_BACKOFF_MS)),
            Err(error) if attempt == attempts => return Err(error),
            Err(_) => thread::sleep(Duration::from_millis(MODEL_RETRY_BACKOFF_MS)),
        }
    }
    unreachable!("model retry attempts always return")
}

fn is_retryable_model_response(status: u16) -> bool {
    matches!(status, 408 | 425 | 429 | 500..=599)
}

fn http_get(address: &str, path: &str) -> Result<HttpClientResponse, RuntimeError> {
    let mut stream = open_outbound_http_stream(address, path)?;
    let request = format!("GET {path} HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\n\r\n");

    stream
        .write_all(request.as_bytes())
        .map_err(|error| RuntimeError::new(format!("failed to send request: {error}")))?;

    read_outbound_http_response(&mut stream)
}

fn open_outbound_http_stream(address: &str, path: &str) -> Result<TcpStream, RuntimeError> {
    if !is_valid_outbound_address(address) {
        return Err(RuntimeError::new(
            "outbound address must be an exact host:port without a scheme, path, or credentials",
        ));
    }
    validate_outbound_http_path(path)?;
    let stream = TcpStream::connect(address)
        .map_err(|error| RuntimeError::new(format!("failed to connect to {address}: {error}")))?;
    let timeout = Some(Duration::from_millis(OUTBOUND_HTTP_TIMEOUT_MS));
    stream
        .set_read_timeout(timeout)
        .and_then(|_| stream.set_write_timeout(timeout))
        .map_err(|error| {
            RuntimeError::new(format!("failed to configure outbound timeout: {error}"))
        })?;
    Ok(stream)
}

fn read_outbound_http_response(stream: &mut TcpStream) -> Result<HttpClientResponse, RuntimeError> {
    let mut response = Vec::new();
    stream
        .take((MAX_OUTBOUND_HTTP_BODY_BYTES + 1) as u64)
        .read_to_end(&mut response)
        .map_err(|error| RuntimeError::new(format!("failed to read response: {error}")))?;
    if response.len() > MAX_OUTBOUND_HTTP_BODY_BYTES {
        return Err(RuntimeError::new(format!(
            "outbound HTTP response exceeds {MAX_OUTBOUND_HTTP_BODY_BYTES} bytes"
        )));
    }
    parse_http_response(&String::from_utf8_lossy(&response))
}

fn ollama_has_model(endpoint: &str, model: &str) -> Result<bool, RuntimeError> {
    Ok(ollama_model_digest(endpoint, model)?.is_some())
}

fn ollama_model_matches_digest(
    endpoint: &str,
    model: &str,
    expected_digest: Option<&str>,
) -> Result<bool, RuntimeError> {
    let Some(actual_digest) = ollama_model_digest(endpoint, model)? else {
        return Ok(false);
    };
    if let Some(expected_digest) = expected_digest {
        if actual_digest != expected_digest {
            return Err(RuntimeError::new(format!(
                "model digest mismatch for `{model}`: expected `{expected_digest}`, found `{actual_digest}`"
            )));
        }
    }
    Ok(true)
}

fn ollama_model_digest(endpoint: &str, model: &str) -> Result<Option<String>, RuntimeError> {
    let response = http_get(endpoint, "/api/tags")?;
    if response.status != 200 {
        return Err(RuntimeError::new(format!(
            "failed to list Ollama models: HTTP {} {}",
            response.status, response.body
        )));
    }

    ollama_model_digest_from_list(&response.body, model)
}

fn ollama_model_digest_from_list(body: &str, model: &str) -> Result<Option<String>, RuntimeError> {
    let mut candidates = vec![model.to_string()];
    if !model.contains(':') {
        candidates.push(format!("{model}:latest"));
    }

    let parsed = serde_json::from_str::<JsonValue>(body)
        .map_err(|error| RuntimeError::new(format!("invalid Ollama model list JSON: {error}")))?;
    let Some(models) = parsed.get("models").and_then(JsonValue::as_array) else {
        return Err(RuntimeError::new("Ollama model list is missing `models`"));
    };
    for entry in models {
        let name = entry.get("name").and_then(JsonValue::as_str);
        let model_name = entry.get("model").and_then(JsonValue::as_str);
        if candidates.iter().any(|candidate| {
            Some(candidate.as_str()) == name || Some(candidate.as_str()) == model_name
        }) {
            let digest = entry
                .get("digest")
                .and_then(JsonValue::as_str)
                .ok_or_else(|| {
                    RuntimeError::new(format!("Ollama model `{model}` is missing a digest"))
                })?;
            return normalize_model_digest(digest).map(Some);
        }
    }
    Ok(None)
}

struct PeerHealthResult {
    healthy: bool,
    status: Option<i64>,
    error: Option<String>,
}

fn peer_health_check(peer: &PeerValue) -> PeerHealthResult {
    match http_get(&peer.address, "/health") {
        Ok(response) if response.status == 200 => PeerHealthResult {
            healthy: true,
            status: Some(response.status as i64),
            error: None,
        },
        Ok(response) => PeerHealthResult {
            healthy: false,
            status: Some(response.status as i64),
            error: Some(response.body),
        },
        Err(error) => PeerHealthResult {
            healthy: false,
            status: None,
            error: Some(error.message),
        },
    }
}

fn peer_health_json_from_result(peer: &PeerValue, health: &PeerHealthResult) -> String {
    match (health.healthy, health.status, health.error.as_deref()) {
        (true, Some(status), _) => format!(
            r#"{{"name":"{}","address":"{}","healthy":true,"status":{},"checkedAt":{}}}"#,
            escape_json_string(&peer.name),
            escape_json_string(&peer.address),
            status,
            peer.last_health_at
        ),
        (false, Some(status), Some(error)) => format!(
            r#"{{"name":"{}","address":"{}","healthy":false,"status":{},"error":"{}","checkedAt":{}}}"#,
            escape_json_string(&peer.name),
            escape_json_string(&peer.address),
            status,
            escape_json_string(error),
            peer.last_health_at
        ),
        (false, _, Some(error)) => format!(
            r#"{{"name":"{}","address":"{}","healthy":false,"error":"{}","checkedAt":{}}}"#,
            escape_json_string(&peer.name),
            escape_json_string(&peer.address),
            escape_json_string(error),
            peer.last_health_at
        ),
        _ => format!(
            r#"{{"name":"{}","address":"{}","healthy":false,"checkedAt":{}}}"#,
            escape_json_string(&peer.name),
            escape_json_string(&peer.address),
            peer.last_health_at
        ),
    }
}

fn peer_send_json(peer: &PeerValue, path: &str, body: &str, retries: i64) -> String {
    let attempts = retries.max(0) + 1;
    let mut last_error = String::new();

    for attempt in 1..=attempts {
        match http_post(&peer.address, path, "application/json", body.as_bytes()) {
            Ok(response) if (200..300).contains(&response.status) => {
                return format!(
                    r#"{{"name":"{}","address":"{}","ok":true,"attempts":{},"status":{},"body":"{}"}}"#,
                    escape_json_string(&peer.name),
                    escape_json_string(&peer.address),
                    attempt,
                    response.status,
                    escape_json_string(&response.body)
                );
            }
            Ok(response) => {
                last_error = format!("HTTP {} {}", response.status, response.body);
            }
            Err(error) => {
                last_error = error.message;
            }
        }
    }

    format!(
        r#"{{"name":"{}","address":"{}","ok":false,"attempts":{},"error":"{}"}}"#,
        escape_json_string(&peer.name),
        escape_json_string(&peer.address),
        attempts,
        escape_json_string(&last_error)
    )
}

fn normalize_model_digest(digest: &str) -> Result<String, RuntimeError> {
    let digest = digest
        .trim()
        .strip_prefix("sha256:")
        .unwrap_or(digest.trim());
    if digest.len() != 64
        || !digest
            .chars()
            .all(|character| character.is_ascii_hexdigit())
    {
        return Err(RuntimeError::new(
            "model digest must be a SHA-256 hexadecimal value",
        ));
    }
    Ok(digest.to_ascii_lowercase())
}

fn model_cache_key(endpoint: &str, model: &str, expected_digest: Option<&str>) -> String {
    match expected_digest {
        Some(digest) => format!("{endpoint}/{model}@{digest}"),
        None => format!("{endpoint}/{model}"),
    }
}

fn query_param(path: &str, name: &str) -> Option<String> {
    let query = path.split_once('?')?.1;
    query.split('&').find_map(|pair| {
        let (key, value) = pair.split_once('=')?;
        (url_decode(key) == name).then(|| url_decode(value))
    })
}

fn route_params(pattern: &str, path: &str) -> Option<HashMap<String, String>> {
    let pattern_segments = pattern.strip_prefix('/')?.split('/').collect::<Vec<_>>();
    let path_segments = path.strip_prefix('/')?.split('/').collect::<Vec<_>>();
    if pattern_segments.len() != path_segments.len() {
        return None;
    }

    let mut params = HashMap::new();
    for (pattern_segment, path_segment) in pattern_segments.into_iter().zip(path_segments) {
        if let Some(name) = pattern_segment.strip_prefix(':') {
            if name.is_empty()
                || !name
                    .chars()
                    .all(|character| character.is_ascii_alphanumeric() || character == '_')
                || path_segment.is_empty()
                || params.contains_key(name)
            {
                return None;
            }
            params.insert(name.to_string(), url_decode(path_segment));
        } else if pattern_segment != path_segment {
            return None;
        }
    }
    Some(params)
}

fn read_http_request(
    stream: &mut TcpStream,
    max_request_bytes: usize,
) -> Result<String, RuntimeError> {
    let mut buffer = [0; 8192];
    let mut bytes = Vec::new();
    let mut header_end = None;

    loop {
        let count = stream
            .read(&mut buffer)
            .map_err(|error| RuntimeError::new(format!("failed to read request: {error}")))?;
        if count == 0 {
            break;
        }

        bytes.extend_from_slice(&buffer[..count]);

        if header_end.is_none() {
            header_end = find_header_end(&bytes);
            if header_end.is_none() && bytes.len() > MAX_HEADER_BYTES {
                return Err(RuntimeError::new("request headers too large"));
            }
        }

        if let Some(header_end) = header_end {
            let headers = String::from_utf8_lossy(&bytes[..header_end]);
            let content_length = request_content_length(&headers)?;
            if content_length > max_request_bytes {
                return Err(RuntimeError::new("request body too large"));
            }
            if bytes.len() >= header_end + 4 + content_length {
                break;
            }
        }

        if bytes.len() > max_request_bytes {
            return Err(RuntimeError::new("request body too large"));
        }
    }

    Ok(String::from_utf8_lossy(&bytes).to_string())
}

fn find_header_end(bytes: &[u8]) -> Option<usize> {
    bytes.windows(4).position(|window| window == b"\r\n\r\n")
}

fn request_content_length(headers: &str) -> Result<usize, RuntimeError> {
    let mut content_length = None;
    for line in headers.lines().skip(1) {
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        if name.eq_ignore_ascii_case("transfer-encoding") {
            return Err(RuntimeError::new("transfer-encoding is not supported"));
        }
        if !name.eq_ignore_ascii_case("content-length") {
            continue;
        }
        let value = value
            .trim()
            .parse::<usize>()
            .map_err(|_| RuntimeError::new("invalid content-length"))?;
        if let Some(previous) = content_length {
            if previous != value {
                return Err(RuntimeError::new("conflicting content-length headers"));
            }
        } else {
            content_length = Some(value);
        }
    }
    Ok(content_length.unwrap_or(0))
}

fn parse_http_headers(raw: &str) -> Result<HashMap<String, String>, RuntimeError> {
    let head = raw
        .split_once("\r\n\r\n")
        .map(|(head, _)| head)
        .unwrap_or(raw);
    let mut headers = HashMap::new();
    for line in head.lines().skip(1) {
        let Some((name, value)) = line.split_once(':') else {
            return Err(RuntimeError::new("malformed request header"));
        };
        let name = name.trim();
        let value = value.trim();
        if name.is_empty()
            || !name
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
            || value.contains(['\r', '\n'])
        {
            return Err(RuntimeError::new("invalid request header"));
        }
        headers
            .entry(name.to_ascii_lowercase())
            .and_modify(|existing: &mut String| {
                existing.push_str(",");
                existing.push_str(value);
            })
            .or_insert_with(|| value.to_string());
    }
    Ok(headers)
}

fn request_cookie(headers: &HashMap<String, String>, name: &str) -> Option<String> {
    if name.is_empty()
        || !name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
    {
        return None;
    }
    headers.get("cookie").and_then(|header| {
        header.split(';').find_map(|part| {
            let (key, value) = part.trim().split_once('=')?;
            (key == name).then(|| value.to_string())
        })
    })
}

fn ollama_generate_body(model: &str, prompt: &str, image: Option<&str>, stream: bool) -> String {
    let base = format!(
        r#""model":"{}","prompt":"{}","stream":{}"#,
        escape_json_string(model),
        escape_json_string(prompt),
        stream
    );

    match image {
        Some(image) if !image.is_empty() => format!(
            r#"{{{},"images":["{}"]}}"#,
            base,
            escape_json_string(strip_data_url_prefix(image))
        ),
        _ => format!("{{{base}}}"),
    }
}

fn ollama_embedding_body(model: &str, prompt: &str) -> String {
    format!(
        r#"{{"model":"{}","prompt":"{}"}}"#,
        escape_json_string(model),
        escape_json_string(prompt)
    )
}

fn strip_data_url_prefix(image: &str) -> &str {
    image.split_once(',').map(|(_, data)| data).unwrap_or(image)
}

fn media_mime_type(path: &str) -> &'static str {
    match Path::new(path)
        .extension()
        .and_then(|extension| extension.to_str())
        .map(|extension| extension.to_ascii_lowercase())
        .as_deref()
    {
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("svg") => "image/svg+xml",
        Some("mp3") => "audio/mpeg",
        Some("wav") => "audio/wav",
        Some("ogg") => "audio/ogg",
        Some("mp4") => "video/mp4",
        Some("webm") => "video/webm",
        Some("mov") => "video/quicktime",
        Some("txt") => "text/plain",
        _ => "application/octet-stream",
    }
}

fn save_base64_media(
    data: &str,
    path: &str,
    max_media_bytes: usize,
) -> Result<usize, RuntimeError> {
    require_media_path(path)?;
    require_allowed_data_url(data)?;
    let bytes = decode_base64(strip_data_url_prefix(data))?;
    if bytes.len() > max_media_bytes {
        return Err(RuntimeError::new(format!(
            "media payload too large: maximum {} bytes",
            max_media_bytes
        )));
    }
    if let Some(parent) = Path::new(path).parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|error| {
                RuntimeError::new(format!(
                    "failed to create media directory `{}`: {error}",
                    parent.display()
                ))
            })?;
        }
    }
    fs::write(path, &bytes).map_err(|error| {
        RuntimeError::new(format!("failed to save media file `{path}`: {error}"))
    })?;
    Ok(bytes.len())
}

fn require_media_path(path: &str) -> Result<(), RuntimeError> {
    let path = Path::new(path);
    let mut components = path.components();
    let Some(first) = components.next() else {
        return Err(RuntimeError::new("media path is empty"));
    };

    if first.as_os_str() != MEDIA_ROOT {
        return Err(RuntimeError::new("media paths must stay under `media/`"));
    }

    if path
        .components()
        .any(|component| matches!(component, std::path::Component::ParentDir))
    {
        return Err(RuntimeError::new("media paths cannot contain `..`"));
    }

    Ok(())
}

fn require_allowed_data_url(data: &str) -> Result<(), RuntimeError> {
    let Some((header, _)) = data.split_once(',') else {
        return Ok(());
    };
    if !header.starts_with("data:") || !header.ends_with(";base64") {
        return Err(RuntimeError::new("media data URL must be base64 encoded"));
    }
    let mime = &header["data:".len()..header.len() - ";base64".len()];
    if is_allowed_media_mime(mime) {
        Ok(())
    } else {
        Err(RuntimeError::new(format!(
            "unsupported media MIME `{mime}`"
        )))
    }
}

fn is_allowed_media_mime(mime: &str) -> bool {
    matches!(
        mime,
        "image/png"
            | "image/jpeg"
            | "image/gif"
            | "image/webp"
            | "audio/mpeg"
            | "audio/wav"
            | "audio/ogg"
            | "video/mp4"
            | "video/webm"
            | "video/quicktime"
            | "text/plain"
    )
}

fn python_executable() -> PathBuf {
    if let Some(configured_python) = env::var_os("OOX_ONNX_PYTHON") {
        let configured_python = PathBuf::from(configured_python);
        if configured_python.is_file() {
            return configured_python;
        }
    }

    let local_python = Path::new(".venv/bin/python");
    if local_python.exists() {
        local_python.to_path_buf()
    } else {
        PathBuf::from("python3")
    }
}

fn onnx_image_executor_script() -> Result<PathBuf, RuntimeError> {
    let script = Path::new("scripts/oox_onnx_image.py");
    if script.exists() {
        Ok(script.to_path_buf())
    } else {
        Err(RuntimeError::new(
            "ONNX executor script is missing at `scripts/oox_onnx_image.py`",
        ))
    }
}

fn generated_image_path() -> Result<PathBuf, RuntimeError> {
    let dir = Path::new("media/generated");
    fs::create_dir_all(dir).map_err(|err| {
        RuntimeError::new(format!(
            "failed to create generated image directory `{}`: {err}",
            dir.display()
        ))
    })?;
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|err| RuntimeError::new(format!("system clock error: {err}")))?
        .as_millis();
    Ok(dir.join(format!("image-{millis}.png")))
}

fn generated_image_result(output: &Path, bytes: &[u8]) -> String {
    let path = output.to_string_lossy();
    let url = format!("/{}", path);
    let data_url = format!("data:image/png;base64,{}", encode_base64(bytes));
    format!(
        r#"{{"dataUrl":"{}","path":"{}","url":"{}","mime":"image/png"}}"#,
        escape_json_string(&data_url),
        escape_json_string(&path),
        escape_json_string(&url)
    )
}

fn generated_image_response(result: &str) -> String {
    if result.trim_start().starts_with('{') {
        result.to_string()
    } else {
        format!(r#"{{"dataUrl":"{}"}}"#, escape_json_string(result))
    }
}

fn image_progress_path(id: u64) -> Result<PathBuf, RuntimeError> {
    let dir = progress_store_dir();
    fs::create_dir_all(dir).map_err(|err| {
        RuntimeError::new(format!(
            "failed to create progress directory `{}`: {err}",
            dir.display()
        ))
    })?;
    Ok(dir.join(format!("{id}.json")))
}

fn load_image_progress(path: &Path) -> Result<Option<(i64, String)>, RuntimeError> {
    if !path.exists() {
        return Ok(None);
    }

    let body = fs::read_to_string(path).map_err(|err| {
        RuntimeError::new(format!(
            "failed to read progress file `{}`: {err}",
            path.display()
        ))
    })?;
    let progress = extract_json_number_field(&body, "progress").unwrap_or(0);
    let stage = extract_json_string_field(&body, "stage").unwrap_or_default();
    Ok(Some((progress.clamp(0, 100), stage)))
}

fn executor_progress_update(line: &str) -> Option<(i64, String)> {
    let progress = extract_json_number_field(line, "progress")?;
    let stage = extract_json_string_field(line, "stage")?;
    Some((progress.clamp(0, 100), stage))
}

fn apply_image_job_progress(
    job: &mut JobValue,
    progress: i64,
    stage: String,
) -> Result<bool, RuntimeError> {
    if progress <= job.progress && (stage.is_empty() || stage == job.stage) {
        return Ok(true);
    }
    job.progress = progress.max(job.progress);
    if !stage.is_empty() {
        job.stage = stage;
    }
    job.updated_at = now_epoch_ms();
    update_worker_job_progress(job)
}

fn generate_image_for_worker(
    model: &ImageModelValue,
    prompt: &str,
) -> Result<String, RuntimeError> {
    match model.provider {
        ImageModelProvider::Native => Err(RuntimeError::new(format!(
            "native image generation backend is not installed yet for prompt `{prompt}`"
        ))),
        ImageModelProvider::Onnx => generate_onnx_image_for_worker(&model.model, prompt),
    }
}

fn complete_with_model_value(
    model: &LocalModelValue,
    prompt: &str,
    image: Option<&str>,
    retry_attempts: usize,
) -> Result<String, RuntimeError> {
    match model.provider {
        LocalModelProvider::Ollama => {
            let body = ollama_generate_body(&model.model, prompt, image, false);
            let response = ollama_post_with_retry(
                &model.endpoint,
                "/api/generate",
                body.as_bytes(),
                retry_attempts,
            )?;

            if response.status != 200 {
                return Err(RuntimeError::new(format!(
                    "Ollama returned HTTP {}: {}",
                    response.status, response.body
                )));
            }

            extract_json_string_field(&response.body, "response").ok_or_else(|| {
                RuntimeError::new("Ollama response did not include a string `response` field")
            })
        }
    }
}

fn embed_with_model_value(
    model: &EmbeddingModelValue,
    text: &str,
    retry_attempts: usize,
) -> Result<String, RuntimeError> {
    match model.provider {
        EmbeddingModelProvider::Ollama => {
            let body = ollama_embedding_body(&model.model, text);
            let response = ollama_post_with_retry(
                &model.endpoint,
                "/api/embeddings",
                body.as_bytes(),
                retry_attempts,
            )?;

            if response.status != 200 {
                return Err(RuntimeError::new(format!(
                    "Ollama returned HTTP {}: {}",
                    response.status, response.body
                )));
            }

            extract_json_array_field(&response.body, "embedding").ok_or_else(|| {
                RuntimeError::new("Ollama response did not include an `embedding` array")
            })
        }
    }
}

fn remote_tool_request_body(input: &str) -> Result<String, RuntimeError> {
    bounded_json_encode(&serde_json::json!({ "input": input }))
}

fn text_job_result(model: &LocalModelValue, text: &str) -> String {
    format!(
        r#"{{"text":"{}","model":"{}","backend":"{}"}}"#,
        escape_json_string(text),
        escape_json_string(&model.model),
        local_model_backend_name(&model.provider)
    )
}

fn embedding_job_result(model: &EmbeddingModelValue, embedding: &str) -> String {
    format!(
        r#"{{"embedding":{},"model":"{}","backend":"{}"}}"#,
        embedding,
        escape_json_string(&model.model),
        embedding_model_backend_name(&model.provider)
    )
}

fn claim_worker_job(
    job: JobValue,
    progress: i64,
    stage: &str,
) -> Result<Option<JobValue>, RuntimeError> {
    let _process_guard = job_admission_lock();
    let _file_guard = acquire_job_admission_file_lock()?;
    let Some(mut persisted) = load_job(job.id)? else {
        return Ok(None);
    };
    if persisted.status != JobStatus::Pending {
        return Ok(None);
    }
    persisted.status = JobStatus::Running;
    persisted.progress = progress;
    persisted.stage = stage.to_string();
    persisted.updated_at = now_epoch_ms();
    save_job(&persisted)?;
    Ok(Some(persisted))
}

fn cancel_persisted_job(id: u64) -> Result<JobValue, RuntimeError> {
    let _process_guard = job_admission_lock();
    let _file_guard = acquire_job_admission_file_lock()?;
    let Some(mut job) = load_job(id)? else {
        return Err(RuntimeError::new(format!("unknown job `{id}`")));
    };
    if job_is_terminal(&job.status) {
        return Err(RuntimeError::new(format!(
            "cannot cancel terminal job `{id}`"
        )));
    }
    job.status = JobStatus::Canceled;
    job.stage = "canceled".to_string();
    job.updated_at = now_epoch_ms();
    save_job(&job)?;
    Ok(job)
}

fn finish_worker_job(running: JobValue, result: Result<String, RuntimeError>) {
    let _process_guard = job_admission_lock();
    let Ok(_file_guard) = acquire_job_admission_file_lock() else {
        return;
    };
    let Ok(Some(persisted)) = load_job(running.id) else {
        return;
    };
    if persisted.status != JobStatus::Running {
        return;
    }
    let (status, result) = match result {
        Ok(result) => (JobStatus::Complete, result),
        Err(error) => (JobStatus::Failed, error.message),
    };
    let finished = JobValue {
        id: persisted.id,
        name: persisted.name,
        status,
        progress: 100,
        stage: "finished".to_string(),
        result: Some(result),
        on_complete: persisted.on_complete,
        created_at: persisted.created_at,
        updated_at: now_epoch_ms(),
    };
    let _ = save_job(&finished);
}

fn update_worker_job_progress(job: &JobValue) -> Result<bool, RuntimeError> {
    let _process_guard = job_admission_lock();
    let _file_guard = acquire_job_admission_file_lock()?;
    let Some(mut persisted) = load_job(job.id)? else {
        return Ok(false);
    };
    if persisted.status != JobStatus::Running {
        return Ok(false);
    }
    persisted.progress = job.progress;
    persisted.stage = job.stage.clone();
    persisted.updated_at = job.updated_at;
    save_job(&persisted)?;
    Ok(true)
}

fn worker_job_is_canceled(id: u64) -> bool {
    matches!(load_job(id), Ok(Some(job)) if job.status == JobStatus::Canceled)
}

fn generate_image_for_job(
    model: &ImageModelValue,
    prompt: &str,
    job: &mut JobValue,
    timeout_ms: usize,
) -> Result<String, RuntimeError> {
    match model.provider {
        ImageModelProvider::Native => Err(RuntimeError::new(format!(
            "native image generation backend is not installed yet for prompt `{prompt}`"
        ))),
        ImageModelProvider::Onnx => {
            generate_onnx_image_for_job(&model.model, prompt, job, timeout_ms)
        }
    }
}

fn generate_onnx_image_for_worker(model_path: &str, prompt: &str) -> Result<String, RuntimeError> {
    let model_dir = Path::new(model_path);
    let missing_files = missing_onnx_diffusion_files(model_dir);
    if !missing_files.is_empty() {
        return Err(RuntimeError::new(format!(
            "missing ONNX model files ({})",
            missing_files.join(",")
        )));
    }

    let executor = onnx_image_executor_script()?;
    let output = generated_image_path()?;
    let status = Command::new(python_executable())
        .arg(&executor)
        .arg(model_path)
        .arg(prompt)
        .arg(&output)
        .output()
        .map_err(|err| RuntimeError::new(format!("failed to start ONNX executor: {err}")))?;

    if !status.status.success() {
        let stderr = String::from_utf8_lossy(&status.stderr).trim().to_string();
        let detail = if stderr.is_empty() {
            "ONNX executor failed without an error message".to_string()
        } else {
            stderr
        };
        return Err(RuntimeError::new(detail));
    }

    let bytes = fs::read(&output).map_err(|err| {
        RuntimeError::new(format!(
            "ONNX executor did not produce an image at `{}`: {err}",
            output.display()
        ))
    })?;

    Ok(generated_image_result(&output, &bytes))
}

fn generate_onnx_image_for_job(
    model_path: &str,
    prompt: &str,
    job: &mut JobValue,
    timeout_ms: usize,
) -> Result<String, RuntimeError> {
    let model_dir = Path::new(model_path);
    let missing_files = missing_onnx_diffusion_files(model_dir);
    if !missing_files.is_empty() {
        return Err(RuntimeError::new(format!(
            "missing ONNX model files ({})",
            missing_files.join(",")
        )));
    }

    let executor = onnx_image_executor_script()?;
    let output = generated_image_path()?;
    let progress_path = image_progress_path(job.id)?;
    let _ = fs::remove_file(&progress_path);
    let mut child = Command::new(python_executable())
        .arg(&executor)
        .arg("--progress")
        .arg(&progress_path)
        .arg(model_path)
        .arg(prompt)
        .arg(&output)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|err| RuntimeError::new(format!("failed to start ONNX executor: {err}")))?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| RuntimeError::new("ONNX executor stdout was not captured"))?;
    let (progress_sender, progress_receiver) = mpsc::channel();
    let progress_reader = thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            let _ = progress_sender.send(line);
        }
    });

    let started = Instant::now();
    let timeout = Duration::from_millis(timeout_ms as u64);
    loop {
        if worker_job_is_canceled(job.id) {
            let _ = child.kill();
            let _ = child.wait();
            let _ = fs::remove_file(&progress_path);
            return Err(RuntimeError::new("ONNX image generation canceled"));
        }

        for line in progress_receiver.try_iter() {
            if let Some((progress, stage)) = executor_progress_update(&line) {
                if !apply_image_job_progress(job, progress, stage)? {
                    let _ = child.kill();
                    let _ = child.wait();
                    let _ = fs::remove_file(&progress_path);
                    return Err(RuntimeError::new("ONNX image generation canceled"));
                }
            }
        }

        if let Some((progress, stage)) = load_image_progress(&progress_path)? {
            if !apply_image_job_progress(job, progress, stage)? {
                let _ = child.kill();
                let _ = child.wait();
                let _ = fs::remove_file(&progress_path);
                return Err(RuntimeError::new("ONNX image generation canceled"));
            }
        }

        if child
            .try_wait()
            .map_err(|err| RuntimeError::new(format!("failed to poll ONNX executor: {err}")))?
            .is_some()
        {
            break;
        }

        if started.elapsed() >= timeout {
            let _ = child.kill();
            let _ = child.wait();
            let _ = fs::remove_file(&progress_path);
            return Err(RuntimeError::new(format!(
                "ONNX image generation exceeded the configured jobs.image_timeout_ms ({timeout_ms}ms)"
            )));
        }

        thread::sleep(Duration::from_millis(100));
    }

    let output_status = child
        .wait_with_output()
        .map_err(|err| RuntimeError::new(format!("failed to read ONNX executor output: {err}")))?;
    let _ = progress_reader.join();

    if !output_status.status.success() {
        let stderr = String::from_utf8_lossy(&output_status.stderr)
            .trim()
            .to_string();
        let detail = if stderr.is_empty() {
            "ONNX executor failed without an error message".to_string()
        } else {
            stderr
        };
        return Err(RuntimeError::new(detail));
    }

    let bytes = fs::read(&output).map_err(|err| {
        RuntimeError::new(format!(
            "ONNX executor did not produce an image at `{}`: {err}",
            output.display()
        ))
    })?;

    let _ = fs::remove_file(progress_path);
    Ok(generated_image_result(&output, &bytes))
}

fn job_store_dir() -> PathBuf {
    PathBuf::from(JOB_ROOT)
}

fn job_admission_lock() -> MutexGuard<'static, ()> {
    static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    LOCK.get_or_init(|| Mutex::new(()))
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

struct JobAdmissionFileLock {
    _file: File,
}

fn job_admission_lock_path() -> PathBuf {
    job_store_dir().join(".admission.lock")
}

fn acquire_job_admission_file_lock() -> Result<JobAdmissionFileLock, RuntimeError> {
    let directory = job_store_dir();
    fs::create_dir_all(&directory).map_err(|error| {
        RuntimeError::new(format!(
            "failed to create job store `{}`: {error}",
            directory.display()
        ))
    })?;
    let path = job_admission_lock_path();
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .open(&path)
        .map_err(|error| {
            RuntimeError::new(format!(
                "failed to open job admission lock `{}`: {error}",
                path.display()
            ))
        })?;
    let deadline = Instant::now() + Duration::from_millis(JOB_ADMISSION_LOCK_TIMEOUT_MS);
    loop {
        match file.try_lock() {
            Ok(()) => return Ok(JobAdmissionFileLock { _file: file }),
            Err(TryLockError::WouldBlock) if Instant::now() < deadline => {
                thread::sleep(Duration::from_millis(10));
            }
            Err(TryLockError::WouldBlock) => {
                return Err(RuntimeError::new(format!(
                    "timed out waiting for the job admission lock after {JOB_ADMISSION_LOCK_TIMEOUT_MS}ms"
                )));
            }
            Err(TryLockError::Error(error)) => {
                return Err(RuntimeError::new(format!(
                    "failed to acquire job admission lock `{}`: {error}",
                    path.display()
                )));
            }
        }
    }
}

fn peer_store_dir() -> PathBuf {
    PathBuf::from(PEER_ROOT)
}

fn progress_store_dir() -> &'static Path {
    Path::new("build/runtime/progress")
}

fn job_store_path(id: u64) -> PathBuf {
    job_store_dir().join(format!("{id}.json"))
}

fn peer_store_path(name: &str) -> PathBuf {
    peer_store_dir().join(format!("{}.json", hex_encode(name.as_bytes())))
}

fn now_epoch_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
        .min(i64::MAX as u128) as i64
}

fn path_modified_epoch_ms(path: &Path) -> Option<i64> {
    fs::metadata(path)
        .ok()
        .and_then(|metadata| metadata.modified().ok())
        .and_then(|modified| modified.duration_since(UNIX_EPOCH).ok())
        .map(|duration| duration.as_millis().min(i64::MAX as u128) as i64)
}

fn path_file_id(path: &Path) -> Option<u64> {
    path.file_stem()
        .and_then(|stem| stem.to_str())
        .and_then(|stem| stem.parse::<u64>().ok())
}

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        output.push(HEX[(byte >> 4) as usize] as char);
        output.push(HEX[(byte & 0x0f) as usize] as char);
    }
    output
}

fn next_persisted_job_id() -> u64 {
    let Ok(entries) = fs::read_dir(job_store_dir()) else {
        return 1;
    };

    entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            entry
                .path()
                .file_stem()
                .and_then(|stem| stem.to_str())
                .and_then(|stem| stem.parse::<u64>().ok())
        })
        .max()
        .map(|id| id + 1)
        .unwrap_or(1)
}

fn cleanup_terminal_jobs(retention_ms: usize) -> Result<usize, RuntimeError> {
    let cutoff = Duration::from_millis(retention_ms as u64);
    let Ok(entries) = fs::read_dir(job_store_dir()) else {
        return Ok(0);
    };
    let mut removed = 0;

    for entry in entries {
        let entry = entry
            .map_err(|error| RuntimeError::new(format!("failed to read job store: {error}")))?;
        let path = entry.path();
        let Some(id) = path_file_id(&path) else {
            continue;
        };
        let Some(job) = load_job(id)? else {
            continue;
        };
        if !job_is_terminal(&job.status) || !job_is_older_than(&job, cutoff) {
            continue;
        }
        fs::remove_file(&path).map_err(|error| {
            RuntimeError::new(format!(
                "failed to remove job state `{}`: {error}",
                path.display()
            ))
        })?;
        removed += 1;
    }

    Ok(removed)
}

fn cleanup_progress_files(retention_ms: usize) -> Result<usize, RuntimeError> {
    let cutoff = Duration::from_millis(retention_ms as u64);
    let Ok(entries) = fs::read_dir(progress_store_dir()) else {
        return Ok(0);
    };
    let mut removed = 0;

    for entry in entries {
        let entry = entry.map_err(|error| {
            RuntimeError::new(format!("failed to read progress store: {error}"))
        })?;
        let path = entry.path();
        let Some(id) = path_file_id(&path) else {
            continue;
        };
        let remove_for_job_state = load_job(id)?
            .map(|job| job_is_terminal(&job.status))
            .unwrap_or(true);
        if !remove_for_job_state && !file_is_older_than(&path, cutoff)? {
            continue;
        }
        fs::remove_file(&path).map_err(|error| {
            RuntimeError::new(format!(
                "failed to remove progress state `{}`: {error}",
                path.display()
            ))
        })?;
        removed += 1;
    }

    Ok(removed)
}

fn file_is_older_than(path: &Path, cutoff: Duration) -> Result<bool, RuntimeError> {
    let metadata = fs::metadata(path).map_err(|error| {
        RuntimeError::new(format!(
            "failed to read metadata for `{}`: {error}",
            path.display()
        ))
    })?;
    let modified = metadata.modified().map_err(|error| {
        RuntimeError::new(format!(
            "failed to read modified time for `{}`: {error}",
            path.display()
        ))
    })?;
    Ok(modified.elapsed().unwrap_or_default() >= cutoff)
}

fn job_is_older_than(job: &JobValue, cutoff: Duration) -> bool {
    let age_ms = now_epoch_ms().saturating_sub(job.updated_at).max(0) as u128;
    age_ms >= cutoff.as_millis()
}

fn load_all_jobs() -> Result<Vec<JobValue>, RuntimeError> {
    let Ok(entries) = fs::read_dir(job_store_dir()) else {
        return Ok(Vec::new());
    };

    let mut jobs = Vec::new();
    for entry in entries {
        let entry = entry
            .map_err(|error| RuntimeError::new(format!("failed to read job store: {error}")))?;
        let Some(id) = path_file_id(&entry.path()) else {
            continue;
        };
        if let Some(job) = load_job(id)? {
            jobs.push(job);
        }
    }
    Ok(jobs)
}

fn active_job_count(memory_jobs: &HashMap<u64, JobValue>) -> Result<usize, RuntimeError> {
    let mut jobs = load_all_jobs()?;
    for memory_job in memory_jobs.values() {
        if !jobs.iter().any(|job| job.id == memory_job.id) {
            jobs.push(memory_job.clone());
        }
    }

    Ok(jobs
        .iter()
        .filter(|job| matches!(job.status, JobStatus::Pending | JobStatus::Running))
        .count())
}

fn save_peer(peer: &PeerValue) -> Result<(), RuntimeError> {
    validate_peer_name(&peer.name)?;
    validate_peer_address(&peer.address)?;
    let dir = peer_store_dir();
    fs::create_dir_all(&dir).map_err(|error| {
        RuntimeError::new(format!(
            "failed to create peer store `{}`: {error}",
            dir.display()
        ))
    })?;
    let body = format!(
        "{{\n  \"name\": \"{}\",\n  \"address\": \"{}\",\n  \"createdAt\": {},\n  \"updatedAt\": {},\n  \"healthy\": {},\n  \"lastStatus\": {},\n  \"lastError\": \"{}\",\n  \"lastHealthAt\": {}\n}}\n",
        escape_json_string(&peer.name),
        escape_json_string(&peer.address),
        peer.created_at,
        peer.updated_at,
        peer.healthy,
        peer.last_status,
        escape_json_string(&peer.last_error),
        peer.last_health_at
    );
    let path = peer_store_path(&peer.name);
    fs::write(&path, body).map_err(|error| {
        RuntimeError::new(format!(
            "failed to write peer state `{}`: {error}",
            path.display()
        ))
    })
}

fn load_peer(path: &Path) -> Result<Option<PeerValue>, RuntimeError> {
    if !path.exists() {
        return Ok(None);
    }
    let body = fs::read_to_string(path).map_err(|error| {
        RuntimeError::new(format!(
            "failed to read peer state `{}`: {error}",
            path.display()
        ))
    })?;
    let name = extract_json_string_field(&body, "name").ok_or_else(|| {
        RuntimeError::new(format!("peer state `{}` missing name", path.display()))
    })?;
    let address = extract_json_string_field(&body, "address").ok_or_else(|| {
        RuntimeError::new(format!("peer state `{}` missing address", path.display()))
    })?;
    let fallback_time = path_modified_epoch_ms(path).unwrap_or_else(now_epoch_ms);
    let created_at = extract_json_number_field(&body, "createdAt").unwrap_or(fallback_time);
    let updated_at = extract_json_number_field(&body, "updatedAt").unwrap_or(fallback_time);
    let healthy = extract_json_bool_field(&body, "healthy").unwrap_or(false);
    let last_status = extract_json_number_field(&body, "lastStatus").unwrap_or(0);
    let last_error = extract_json_string_field(&body, "lastError").unwrap_or_default();
    let last_health_at = extract_json_number_field(&body, "lastHealthAt").unwrap_or(0);
    validate_peer_name(&name)?;
    validate_peer_address(&address)?;
    Ok(Some(PeerValue {
        name,
        address,
        created_at,
        updated_at,
        healthy,
        last_status,
        last_error,
        last_health_at,
    }))
}

fn load_peer_registry() -> Result<HashMap<String, PeerValue>, RuntimeError> {
    let Ok(entries) = fs::read_dir(peer_store_dir()) else {
        return Ok(HashMap::new());
    };
    let mut peers = HashMap::new();
    for entry in entries {
        let entry = entry
            .map_err(|error| RuntimeError::new(format!("failed to read peer store: {error}")))?;
        if entry.path().extension().and_then(|ext| ext.to_str()) != Some("json") {
            continue;
        }
        if let Some(peer) = load_peer(&entry.path())? {
            peers.insert(peer.name.clone(), peer);
        }
    }
    Ok(peers)
}

fn save_job(job: &JobValue) -> Result<(), RuntimeError> {
    let dir = job_store_dir();
    fs::create_dir_all(&dir).map_err(|error| {
        RuntimeError::new(format!(
            "failed to create job store `{}`: {error}",
            dir.display()
        ))
    })?;

    let result = job.result.clone().unwrap_or_default();
    let callback = job.on_complete.clone().unwrap_or_default();
    let body = format!(
        "{{\n  \"id\": {},\n  \"name\": \"{}\",\n  \"status\": \"{}\",\n  \"progress\": {},\n  \"stage\": \"{}\",\n  \"result\": \"{}\",\n  \"onComplete\": \"{}\",\n  \"createdAt\": {},\n  \"updatedAt\": {}\n}}\n",
        job.id,
        escape_json_string(&job.name),
        job_status_name(&job.status),
        job.progress,
        escape_json_string(&job.stage),
        escape_json_string(&result),
        escape_json_string(&callback),
        job.created_at,
        job.updated_at
    );
    let path = job_store_path(job.id);
    let temporary_path = dir.join(format!(".{}-{}.tmp", job.id, now_epoch_ms()));
    fs::write(&temporary_path, body).map_err(|error| {
        RuntimeError::new(format!(
            "failed to write temporary job state `{}`: {error}",
            temporary_path.display()
        ))
    })?;
    fs::rename(&temporary_path, &path).map_err(|error| {
        let _ = fs::remove_file(&temporary_path);
        RuntimeError::new(format!(
            "failed to publish job state `{}`: {error}",
            path.display()
        ))
    })
}

fn load_job(id: u64) -> Result<Option<JobValue>, RuntimeError> {
    let path = job_store_path(id);
    if !path.exists() {
        return Ok(None);
    }

    let body = fs::read_to_string(&path).map_err(|error| {
        RuntimeError::new(format!(
            "failed to read job state `{}`: {error}",
            path.display()
        ))
    })?;
    let name = extract_json_string_field(&body, "name")
        .ok_or_else(|| RuntimeError::new(format!("job state `{}` missing name", path.display())))?;
    let status = extract_json_string_field(&body, "status").ok_or_else(|| {
        RuntimeError::new(format!("job state `{}` missing status", path.display()))
    })?;
    let progress = extract_json_number_field(&body, "progress").unwrap_or(0);
    let stage = extract_json_string_field(&body, "stage").unwrap_or_default();
    let result = extract_json_string_field(&body, "result").filter(|value| !value.is_empty());
    let on_complete =
        extract_json_string_field(&body, "onComplete").filter(|value| !value.is_empty());
    let fallback_time = path_modified_epoch_ms(&path).unwrap_or_else(now_epoch_ms);
    let created_at = extract_json_number_field(&body, "createdAt").unwrap_or(fallback_time);
    let updated_at = extract_json_number_field(&body, "updatedAt").unwrap_or(fallback_time);
    Ok(Some(JobValue {
        id,
        name,
        status: parse_job_status(&status)?,
        progress,
        stage,
        result,
        on_complete,
        created_at,
        updated_at,
    }))
}

fn check_onnx_executor(model_path: &str) -> Result<(), RuntimeError> {
    let executor = onnx_image_executor_script()?;
    let status = Command::new(python_executable())
        .arg(&executor)
        .arg("--check")
        .arg(model_path)
        .output()
        .map_err(|err| RuntimeError::new(format!("failed to start ONNX executor: {err}")))?;

    if status.status.success() {
        return Ok(());
    }

    let stderr = String::from_utf8_lossy(&status.stderr).trim().to_string();
    if stderr.is_empty() {
        Err(RuntimeError::new("ONNX executor check failed"))
    } else {
        Err(RuntimeError::new(stderr))
    }
}

fn encode_base64(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut output = String::with_capacity(input.len().div_ceil(3) * 4);

    for chunk in input.chunks(3) {
        let b0 = chunk[0];
        let b1 = *chunk.get(1).unwrap_or(&0);
        let b2 = *chunk.get(2).unwrap_or(&0);

        output.push(TABLE[(b0 >> 2) as usize] as char);
        output.push(TABLE[(((b0 & 0b0000_0011) << 4) | (b1 >> 4)) as usize] as char);

        if chunk.len() > 1 {
            output.push(TABLE[(((b1 & 0b0000_1111) << 2) | (b2 >> 6)) as usize] as char);
        } else {
            output.push('=');
        }

        if chunk.len() > 2 {
            output.push(TABLE[(b2 & 0b0011_1111) as usize] as char);
        } else {
            output.push('=');
        }
    }

    output
}

fn decode_base64(input: &str) -> Result<Vec<u8>, RuntimeError> {
    let input = strip_data_url_prefix(input);
    let mut bits = 0u32;
    let mut bit_count = 0u8;
    let mut output = Vec::new();

    for byte in input.bytes().filter(|byte| !byte.is_ascii_whitespace()) {
        if byte == b'=' {
            break;
        }

        let value = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            _ => return Err(RuntimeError::new("invalid base64 media data")),
        } as u32;

        bits = (bits << 6) | value;
        bit_count += 6;

        if bit_count >= 8 {
            bit_count -= 8;
            output.push(((bits >> bit_count) & 0xff) as u8);
        }
    }

    Ok(output)
}

fn stream_ollama_completion(
    model_stream: &ModelStreamValue,
    client: &mut TcpStream,
) -> Result<(), RuntimeError> {
    match model_stream.model.provider {
        LocalModelProvider::Ollama => {
            let body = ollama_generate_body(
                &model_stream.model.model,
                &model_stream.prompt,
                model_stream.image.as_deref(),
                true,
            );
            let mut upstream =
                TcpStream::connect(&model_stream.model.endpoint).map_err(|error| {
                    RuntimeError::new(format!(
                        "failed to connect to {}: {error}",
                        model_stream.model.endpoint
                    ))
                })?;
            let request = format!(
                "POST /api/generate HTTP/1.1\r\nHost: {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                model_stream.model.endpoint,
                body.len()
            );
            upstream
                .write_all(request.as_bytes())
                .and_then(|_| upstream.write_all(body.as_bytes()))
                .map_err(|error| {
                    RuntimeError::new(format!("failed to send Ollama request: {error}"))
                })?;

            let mut buffer = [0; 4096];
            let mut pending = String::new();
            let mut saw_headers = false;

            loop {
                let count = upstream.read(&mut buffer).map_err(|error| {
                    RuntimeError::new(format!("failed to read Ollama stream: {error}"))
                })?;
                if count == 0 {
                    break;
                }

                pending.push_str(&String::from_utf8_lossy(&buffer[..count]));

                if !saw_headers {
                    if let Some((_, body)) = pending.split_once("\r\n\r\n") {
                        pending = body.to_string();
                        saw_headers = true;
                    } else {
                        continue;
                    }
                }

                while let Some(newline) = pending.find('\n') {
                    let line = pending[..newline].trim().to_string();
                    pending = pending[newline + 1..].to_string();
                    if let Some(token) = extract_json_string_field(&line, "response") {
                        client
                            .write_all(token.as_bytes())
                            .and_then(|_| client.flush())
                            .map_err(|error| {
                                RuntimeError::new(format!("failed to stream response: {error}"))
                            })?;
                    }
                }
            }

            if let Some(token) = extract_json_string_field(&pending, "response") {
                client
                    .write_all(token.as_bytes())
                    .and_then(|_| client.flush())
                    .map_err(|error| {
                        RuntimeError::new(format!("failed to stream response: {error}"))
                    })?;
            }

            Ok(())
        }
    }
}

fn parse_http_response(raw: &str) -> Result<HttpClientResponse, RuntimeError> {
    let (head, body) = raw.split_once("\r\n\r\n").unwrap_or((raw, ""));
    let status = head
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|status| status.parse::<u16>().ok())
        .ok_or_else(|| RuntimeError::new("invalid HTTP response status"))?;

    Ok(HttpClientResponse {
        status,
        body: body.to_string(),
    })
}

fn parse_http_body(raw: &str) -> String {
    raw.split_once("\r\n\r\n")
        .map(|(_, body)| body.to_string())
        .unwrap_or_default()
}

fn form_value(body: &str, field: &str) -> Option<String> {
    body.split('&').find_map(|pair| {
        let (key, value) = pair.split_once('=')?;
        (url_decode(key) == field).then(|| url_decode(value))
    })
}

fn url_decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut decoded = String::with_capacity(value.len());
    let mut index = 0;

    while index < bytes.len() {
        match bytes[index] {
            b'+' => {
                decoded.push(' ');
                index += 1;
            }
            b'%' if index + 2 < bytes.len() => {
                let hex = &value[index + 1..index + 3];
                if let Ok(byte) = u8::from_str_radix(hex, 16) {
                    decoded.push(byte as char);
                    index += 3;
                } else {
                    decoded.push('%');
                    index += 1;
                }
            }
            byte => {
                decoded.push(byte as char);
                index += 1;
            }
        }
    }

    decoded
}

fn escape_json_string(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '"' => escaped.push_str("\\\""),
            '\\' => escaped.push_str("\\\\"),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            other => escaped.push(other),
        }
    }
    escaped
}

fn extract_json_string_field(json: &str, field: &str) -> Option<String> {
    let needle = format!(r#""{}":"#, escape_json_string(field));
    let start = json.find(&needle)? + needle.len();
    let rest = json[start..].trim_start();
    let mut chars = rest.chars();
    if chars.next()? != '"' {
        return None;
    }

    let mut value = String::new();
    let mut escaped = false;
    for ch in chars {
        if escaped {
            value.push(match ch {
                'n' => '\n',
                'r' => '\r',
                't' => '\t',
                '"' => '"',
                '\\' => '\\',
                other => other,
            });
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == '"' {
            return Some(value);
        } else {
            value.push(ch);
        }
    }

    None
}

fn extract_json_array_field(json: &str, field: &str) -> Option<String> {
    let needle = format!(r#""{}":"#, escape_json_string(field));
    let start = json.find(&needle)? + needle.len();
    let rest = json[start..].trim_start();
    let mut depth = 0usize;
    let mut in_string = false;
    let mut escaped = false;
    let mut end = None;

    for (index, ch) in rest.char_indices() {
        if index == 0 && ch != '[' {
            return None;
        }

        if escaped {
            escaped = false;
            continue;
        }

        if in_string {
            if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }

        match ch {
            '"' => in_string = true,
            '[' => depth += 1,
            ']' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    end = Some(index + ch.len_utf8());
                    break;
                }
            }
            _ => {}
        }
    }

    end.map(|end| rest[..end].to_string())
}

fn extract_json_number_field(json: &str, field: &str) -> Option<i64> {
    let needle = format!(r#""{}":"#, escape_json_string(field));
    let start = json.find(&needle)? + needle.len();
    let rest = json[start..].trim_start();
    let end = rest
        .find(|ch: char| !ch.is_ascii_digit() && ch != '-')
        .unwrap_or(rest.len());
    rest.get(..end)?.parse::<i64>().ok()
}

fn extract_json_bool_field(json: &str, field: &str) -> Option<bool> {
    let needle = format!(r#""{}":"#, escape_json_string(field));
    let start = json.find(&needle)? + needle.len();
    let rest = json[start..].trim_start();
    if rest.starts_with("true") {
        Some(true)
    } else if rest.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Parser;
    use std::env;
    use std::sync::{Mutex, MutexGuard, OnceLock};

    fn job_store_test_lock() -> MutexGuard<'static, ()> {
        static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
        LOCK.get_or_init(|| Mutex::new(()))
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    #[test]
    fn runs_hello_example() {
        let source = include_str!("../../../examples/hello.oox");
        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        let mut runtime = Runtime::new(&program);

        assert_eq!(runtime.run_main().unwrap(), Value::Unit);
        assert_eq!(
            runtime.take_output(),
            vec!["Hello from Objective Oxide".to_string()]
        );
    }

    #[test]
    fn file_exists_reports_available_paths() {
        let source = r#"
            fn main() {
                println(File.exists("src/lib.rs"));
                println(File.exists("examples/not-real.oox"));
            }
        "#;
        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        let mut runtime = Runtime::new(&program);

        assert_eq!(runtime.run_main().unwrap(), Value::Unit);
        assert_eq!(
            runtime.take_output(),
            vec!["true".to_string(), "false".to_string()]
        );
    }

    #[test]
    fn sqlite_database_binds_parameters_and_returns_json_rows() {
        let path = env::temp_dir().join(format!("objective-oxide-db-{}.sqlite", now_epoch_ms()));
        let locator = format!("sqlite://{}", path.display());
        let mut database = database_open(&locator).unwrap();

        assert_eq!(
            database_execute(
                &database,
                "CREATE TABLE notes (id INTEGER, name TEXT)",
                "[]",
            )
            .unwrap(),
            0
        );
        assert_eq!(
            database_execute(
                &database,
                "INSERT INTO notes (id, name) VALUES (?1, ?2)",
                "[7,\"Ada\"]",
            )
            .unwrap(),
            1
        );
        assert_eq!(
            database_query(&database, "SELECT id, name FROM notes WHERE id = ?1", "[7]",).unwrap(),
            r#"[{"id":7,"name":"Ada"}]"#
        );

        database.closed = true;
        assert_eq!(
            database_query(&database, "SELECT id FROM notes", "[]")
                .unwrap_err()
                .message,
            "database connection is closed"
        );
        let _ = fs::remove_file(path);
    }

    #[test]
    fn postgres_placeholder_translation_preserves_quoted_sql_and_comments() {
        let translated =
            postgres_parameter_sql("SELECT ?1, '?2', \"?3\" -- ?4\n/* ?5 */ WHERE id = ?2")
                .unwrap();
        assert_eq!(
            translated,
            "SELECT $1, '?2', \"?3\" -- ?4\n/* ?5 */ WHERE id = $2"
        );
        assert_eq!(
            postgres_parameter_sql("SELECT ?").unwrap_err().message,
            "PostgreSQL bind placeholders must use numbered `?1` syntax"
        );
    }

    #[test]
    fn sqlite_migrations_are_transactional_and_idempotent() {
        let path = env::temp_dir().join(format!(
            "objective-oxide-migration-{}.sqlite",
            now_epoch_ms()
        ));
        let database = database_open(&format!("sqlite://{}", path.display())).unwrap();
        let sql = "CREATE TABLE products (id TEXT PRIMARY KEY, name TEXT NOT NULL);";
        assert!(database_migrate(&database, "001-products", sql).unwrap());
        assert!(!database_migrate(&database, "001-products", sql).unwrap());
        let rows = database_query(&database, "SELECT id FROM _oox_migrations", "[]").unwrap();
        assert!(rows.contains("001-products"));
        let _ = fs::remove_file(path);
    }

    #[test]
    fn sqlite_transaction_commits_parameterized_batch() {
        let path = env::temp_dir().join(format!(
            "objective-oxide-transaction-{}.sqlite",
            now_epoch_ms()
        ));
        let database = database_open(&format!("sqlite://{}", path.display())).unwrap();
        database_migrate(
            &database,
            "001-items",
            "CREATE TABLE items (id INTEGER PRIMARY KEY, name TEXT NOT NULL);",
        )
        .unwrap();
        let batch = r#"[{"sql":"INSERT INTO items (id, name) VALUES (?1, ?2)","parameters":[1,"Ada"]},{"sql":"INSERT INTO items (id, name) VALUES (?1, ?2)","parameters":[2,"Lin"]}]"#;
        assert_eq!(database_transaction(&database, batch).unwrap(), 2);
        assert!(
            database_query(&database, "SELECT name FROM items ORDER BY id", "[]")
                .unwrap()
                .contains("Ada")
        );
        let _ = fs::remove_file(path);
    }

    #[test]
    fn commerce_schema_migrates_with_inventory_and_payment_idempotency_constraints() {
        let path = env::temp_dir().join(format!(
            "objective-oxide-commerce-{}.sqlite",
            now_epoch_ms()
        ));
        let database = database_open(&format!("sqlite://{}", path.display())).unwrap();
        let schema = include_str!("../../../migrations/001-commerce.sql");
        assert!(database_migrate(&database, "001-commerce", schema).unwrap());
        database_execute(
            &database,
            "INSERT INTO products (id, sku, name, price_cents, currency, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            "[\"p-1\",\"SKU-1\",\"Hat\",2500,\"USD\",1,1]",
        ).unwrap();
        assert!(database_execute(
            &database,
            "INSERT INTO inventory (product_id, available_quantity, reserved_quantity, updated_at) VALUES (?1, ?2, ?3, ?4)",
            "[\"p-1\",2,3,1]",
        ).is_err());
        let _ = fs::remove_file(path);
    }

    #[test]
    fn order_transitions_are_state_guarded_and_allow_only_declared_edges() {
        let path =
            env::temp_dir().join(format!("objective-oxide-orders-{}.sqlite", now_epoch_ms()));
        let database = database_open(&format!("sqlite://{}", path.display())).unwrap();
        database_migrate(
            &database,
            "001-commerce",
            include_str!("../../../migrations/001-commerce.sql"),
        )
        .unwrap();
        database_execute(&database, "INSERT INTO orders (id, status, currency, subtotal_cents, total_cents, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)", "[\"o-1\",\"draft\",\"USD\",100,100,1,1]").unwrap();
        assert!(database_transition_order(&database, "o-1", "draft", "awaiting_payment").unwrap());
        assert!(!database_transition_order(&database, "o-1", "draft", "awaiting_payment").unwrap());
        assert!(
            database_transition_order(&database, "o-1", "awaiting_payment", "fulfilled").is_err()
        );
        let _ = fs::remove_file(path);
    }

    #[test]
    fn checkout_details_are_bound_to_the_customer_and_active_reservations() {
        let path = env::temp_dir().join(format!(
            "objective-oxide-checkout-details-{}.sqlite",
            now_epoch_ms()
        ));
        let database = database_open(&format!("sqlite://{}", path.display())).unwrap();
        database_migrate(
            &database,
            "001-commerce",
            include_str!("../../../migrations/001-commerce.sql"),
        )
        .unwrap();
        database_execute(
            &database,
            "INSERT INTO products (id, sku, name, price_cents, currency, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            "[\"product-checkout\",\"SKU-CHECKOUT\",\"Checkout Item\",2599,\"USD\",1,1]",
        )
        .unwrap();
        database_execute(
            &database,
            "INSERT INTO inventory (product_id, available_quantity, reserved_quantity, updated_at) VALUES (?1, ?2, ?3, ?4)",
            "[\"product-checkout\",2,1,1]",
        )
        .unwrap();
        database_execute(
            &database,
            "INSERT INTO orders (id, customer_id, status, currency, subtotal_cents, total_cents, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            "[\"order-checkout\",\"buyer-checkout\",\"awaiting_payment\",\"USD\",2599,2599,1,1]",
        )
        .unwrap();
        database_execute(
            &database,
            "INSERT INTO inventory_reservations (id, order_id, product_id, quantity, status, expires_at, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            "[\"reservation-checkout\",\"order-checkout\",\"product-checkout\",1,\"active\",9999999999999,1]",
        )
        .unwrap();

        assert_eq!(
            database_checkout_details(&database, "order-checkout", "buyer-checkout").unwrap(),
            r#"{"orderId":"order-checkout","amount":2599}"#
        );
        assert!(database_checkout_details(&database, "order-checkout", "buyer-other").is_err());
        database_execute(
            &database,
            "UPDATE inventory_reservations SET status = 'released' WHERE id = ?1",
            "[\"reservation-checkout\"]",
        )
        .unwrap();
        assert!(database_checkout_details(&database, "order-checkout", "buyer-checkout").is_err());

        let _ = fs::remove_file(path);
    }

    #[test]
    fn checkout_preparation_atomically_snapshots_cart_prices_and_reserves_inventory() {
        let path = env::temp_dir().join(format!(
            "objective-oxide-checkout-preparation-{}.sqlite",
            now_epoch_ms()
        ));
        let database = database_open(&format!("sqlite://{}", path.display())).unwrap();
        database_migrate(
            &database,
            "001-commerce",
            include_str!("../../../migrations/001-commerce.sql"),
        )
        .unwrap();
        database_execute(
            &database,
            "INSERT INTO products (id, sku, name, price_cents, currency, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            "[\"product-ready\",\"SKU-READY\",\"Ready Item\",2599,\"USD\",1,1]",
        )
        .unwrap();
        database_execute(
            &database,
            "INSERT INTO inventory (product_id, available_quantity, updated_at) VALUES (?1, ?2, ?3)",
            "[\"product-ready\",2,1]",
        )
        .unwrap();
        database_execute(
            &database,
            "INSERT INTO carts (id, customer_id, status, currency, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            "[\"cart-ready\",\"buyer-ready\",\"active\",\"USD\",1,1]",
        )
        .unwrap();
        database_execute(
            &database,
            "INSERT INTO cart_items (cart_id, product_id, quantity, unit_price_cents) VALUES (?1, ?2, ?3, ?4)",
            "[\"cart-ready\",\"product-ready\",2,1]",
        )
        .unwrap();

        assert_eq!(
            database_prepare_checkout(
                &database,
                "cart-ready",
                "buyer-ready",
                "order-ready",
                "provider-ready",
            )
            .unwrap(),
            r#"{"ready":true,"orderId":"order-ready","amount":5198}"#
        );
        assert_eq!(
            database_query(
                &database,
                "SELECT status, total_cents, payment_provider FROM orders WHERE id = ?1",
                "[\"order-ready\"]",
            )
            .unwrap(),
            r#"[{"payment_provider":"provider-ready","status":"awaiting_payment","total_cents":5198}]"#
        );
        assert_eq!(
            database_query(
                &database,
                "SELECT unit_price_cents FROM order_items WHERE order_id = ?1",
                "[\"order-ready\"]",
            )
            .unwrap(),
            r#"[{"unit_price_cents":2599}]"#
        );
        assert_eq!(
            database_query(
                &database,
                "SELECT status FROM carts WHERE id = ?1",
                "[\"cart-ready\"]",
            )
            .unwrap(),
            r#"[{"status":"checked_out"}]"#
        );
        assert_eq!(
            database_query(
                &database,
                "SELECT reserved_quantity FROM inventory WHERE product_id = ?1",
                "[\"product-ready\"]",
            )
            .unwrap(),
            r#"[{"reserved_quantity":2}]"#
        );
        assert_eq!(
            database_prepare_checkout(
                &database,
                "cart-ready",
                "buyer-ready",
                "order-repeat",
                "provider-ready",
            )
            .unwrap(),
            r#"{"ready":false}"#
        );

        database_execute(
            &database,
            "INSERT INTO carts (id, customer_id, status, currency, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            "[\"cart-short\",\"buyer-short\",\"active\",\"USD\",1,1]",
        )
        .unwrap();
        database_execute(
            &database,
            "INSERT INTO cart_items (cart_id, product_id, quantity, unit_price_cents) VALUES (?1, ?2, ?3, ?4)",
            "[\"cart-short\",\"product-ready\",1,2599]",
        )
        .unwrap();
        assert_eq!(
            database_prepare_checkout(
                &database,
                "cart-short",
                "buyer-short",
                "order-short",
                "provider-ready",
            )
            .unwrap(),
            r#"{"ready":false}"#
        );
        assert_eq!(
            database_query(
                &database,
                "SELECT status FROM carts WHERE id = ?1",
                "[\"cart-short\"]",
            )
            .unwrap(),
            r#"[{"status":"active"}]"#
        );
        assert_eq!(
            database_query(
                &database,
                "SELECT id FROM orders WHERE id = ?1",
                "[\"order-short\"]",
            )
            .unwrap(),
            "[]"
        );

        let _ = fs::remove_file(path);
    }

    #[test]
    fn inventory_reservations_require_available_stock_and_payment_ready_order() {
        let path = env::temp_dir().join(format!(
            "objective-oxide-reservation-{}.sqlite",
            now_epoch_ms()
        ));
        let database = database_open(&format!("sqlite://{}", path.display())).unwrap();
        database_migrate(
            &database,
            "001-commerce",
            include_str!("../../../migrations/001-commerce.sql"),
        )
        .unwrap();
        database_execute(&database, "INSERT INTO products (id, sku, name, price_cents, currency, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)", "[\"p-1\",\"SKU-1\",\"Hat\",2500,\"USD\",1,1]").unwrap();
        database_execute(&database, "INSERT INTO inventory (product_id, available_quantity, updated_at) VALUES (?1, ?2, ?3)", "[\"p-1\",2,1]").unwrap();
        database_execute(&database, "INSERT INTO orders (id, status, currency, subtotal_cents, total_cents, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)", "[\"o-1\",\"awaiting_payment\",\"USD\",100,100,1,1]").unwrap();
        let expiry = unix_time_ms() as i64 + 60_000;
        assert!(database_reserve_inventory(&database, "o-1", "p-1", 2, expiry).unwrap());
        assert!(!database_reserve_inventory(&database, "o-1", "p-1", 1, expiry).unwrap());
        let rows = database_query(
            &database,
            "SELECT reserved_quantity FROM inventory WHERE product_id = ?1",
            "[\"p-1\"]",
        )
        .unwrap();
        assert!(rows.contains("2"));
        let _ = fs::remove_file(path);
    }

    #[test]
    fn releasing_reservations_restores_reservable_inventory_once() {
        let path =
            env::temp_dir().join(format!("objective-oxide-release-{}.sqlite", now_epoch_ms()));
        let database = database_open(&format!("sqlite://{}", path.display())).unwrap();
        database_migrate(
            &database,
            "001-commerce",
            include_str!("../../../migrations/001-commerce.sql"),
        )
        .unwrap();
        database_execute(&database, "INSERT INTO products (id, sku, name, price_cents, currency, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)", "[\"p-1\",\"SKU-1\",\"Hat\",2500,\"USD\",1,1]").unwrap();
        database_execute(&database, "INSERT INTO inventory (product_id, available_quantity, updated_at) VALUES (?1, ?2, ?3)", "[\"p-1\",2,1]").unwrap();
        database_execute(&database, "INSERT INTO orders (id, status, currency, subtotal_cents, total_cents, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)", "[\"o-1\",\"awaiting_payment\",\"USD\",100,100,1,1]").unwrap();
        assert!(
            database_reserve_inventory(&database, "o-1", "p-1", 2, unix_time_ms() as i64 + 60_000)
                .unwrap()
        );
        assert_eq!(database_release_reservations(&database, "o-1").unwrap(), 1);
        assert_eq!(database_release_reservations(&database, "o-1").unwrap(), 0);
        database_execute(&database, "INSERT INTO orders (id, status, currency, subtotal_cents, total_cents, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)", "[\"o-2\",\"awaiting_payment\",\"USD\",100,100,1,1]").unwrap();
        assert!(
            database_reserve_inventory(&database, "o-2", "p-1", 2, unix_time_ms() as i64 + 60_000)
                .unwrap()
        );
        let _ = fs::remove_file(path);
    }

    #[test]
    fn expiring_reservations_releases_stock_without_a_cancellation_request() {
        let path =
            env::temp_dir().join(format!("objective-oxide-expiry-{}.sqlite", now_epoch_ms()));
        let database = database_open(&format!("sqlite://{}", path.display())).unwrap();
        database_migrate(
            &database,
            "001-commerce",
            include_str!("../../../migrations/001-commerce.sql"),
        )
        .unwrap();
        database_execute(&database, "INSERT INTO products (id, sku, name, price_cents, currency, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)", "[\"p-1\",\"SKU-1\",\"Hat\",2500,\"USD\",1,1]").unwrap();
        database_execute(&database, "INSERT INTO inventory (product_id, available_quantity, updated_at) VALUES (?1, ?2, ?3)", "[\"p-1\",1,1]").unwrap();
        database_execute(&database, "INSERT INTO orders (id, status, currency, subtotal_cents, total_cents, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)", "[\"o-1\",\"awaiting_payment\",\"USD\",100,100,1,1]").unwrap();
        let expiry = unix_time_ms() as i64 + 1;
        assert!(database_reserve_inventory(&database, "o-1", "p-1", 1, expiry).unwrap());
        assert_eq!(
            database_release_expired_reservations(&database, expiry).unwrap(),
            1
        );
        assert_eq!(
            database_release_expired_reservations(&database, expiry).unwrap(),
            0
        );
        let _ = fs::remove_file(path);
    }

    #[test]
    fn consuming_reservations_requires_payment_and_is_idempotent() {
        let path =
            env::temp_dir().join(format!("objective-oxide-consume-{}.sqlite", now_epoch_ms()));
        let database = database_open(&format!("sqlite://{}", path.display())).unwrap();
        database_migrate(
            &database,
            "001-commerce",
            include_str!("../../../migrations/001-commerce.sql"),
        )
        .unwrap();
        database_execute(&database, "INSERT INTO products (id, sku, name, price_cents, currency, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)", "[\"p-1\",\"SKU-1\",\"Hat\",2500,\"USD\",1,1]").unwrap();
        database_execute(&database, "INSERT INTO inventory (product_id, available_quantity, updated_at) VALUES (?1, ?2, ?3)", "[\"p-1\",2,1]").unwrap();
        database_execute(&database, "INSERT INTO orders (id, status, currency, subtotal_cents, total_cents, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)", "[\"o-1\",\"awaiting_payment\",\"USD\",100,100,1,1]").unwrap();
        assert!(
            database_reserve_inventory(&database, "o-1", "p-1", 2, unix_time_ms() as i64 + 60_000)
                .unwrap()
        );
        assert_eq!(database_consume_reservations(&database, "o-1").unwrap(), 0);
        assert!(database_transition_order(&database, "o-1", "awaiting_payment", "paid").unwrap());
        assert_eq!(database_consume_reservations(&database, "o-1").unwrap(), 1);
        assert_eq!(database_consume_reservations(&database, "o-1").unwrap(), 0);
        let rows = database_query(
            &database,
            "SELECT available_quantity, reserved_quantity FROM inventory WHERE product_id = ?1",
            "[\"p-1\"]",
        )
        .unwrap();
        assert!(rows.contains("0"));
        let _ = fs::remove_file(path);
    }

    #[test]
    fn concurrent_inventory_reservations_do_not_oversell() {
        let path = env::temp_dir().join(format!(
            "objective-oxide-concurrent-reservation-{}.sqlite",
            now_epoch_ms()
        ));
        let database = database_open(&format!("sqlite://{}", path.display())).unwrap();
        database_migrate(
            &database,
            "001-commerce",
            include_str!("../../../migrations/001-commerce.sql"),
        )
        .unwrap();
        database_execute(
            &database,
            "INSERT INTO products (id, sku, name, price_cents, currency, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            "[\"p-race\",\"SKU-RACE\",\"Limited Item\",2500,\"USD\",1,1]",
        )
        .unwrap();
        database_execute(
            &database,
            "INSERT INTO inventory (product_id, available_quantity, updated_at) VALUES (?1, ?2, ?3)",
            "[\"p-race\",1,1]",
        )
        .unwrap();
        for order_id in ["order-race-a", "order-race-b"] {
            database_execute(
                &database,
                "INSERT INTO orders (id, status, currency, subtotal_cents, total_cents, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                &format!("[\"{order_id}\",\"awaiting_payment\",\"USD\",2500,2500,1,1]"),
            )
            .unwrap();
        }

        let barrier = std::sync::Arc::new(std::sync::Barrier::new(2));
        let expiry = unix_time_ms() as i64 + 60_000;
        let first_database = database.clone();
        let first_barrier = barrier.clone();
        let first = thread::spawn(move || {
            first_barrier.wait();
            database_reserve_inventory(&first_database, "order-race-a", "p-race", 1, expiry)
        });
        let second_database = database.clone();
        let second_barrier = barrier.clone();
        let second = thread::spawn(move || {
            second_barrier.wait();
            database_reserve_inventory(&second_database, "order-race-b", "p-race", 1, expiry)
        });

        let results = [first.join().unwrap(), second.join().unwrap()];
        assert!(results.iter().all(Result::is_ok), "{results:?}");
        assert_eq!(
            results
                .iter()
                .filter(|result| matches!(result, Ok(true)))
                .count(),
            1
        );
        assert_eq!(
            database_query(
                &database,
                "SELECT reserved_quantity FROM inventory WHERE product_id = ?1",
                "[\"p-race\"]",
            )
            .unwrap(),
            r#"[{"reserved_quantity":1}]"#
        );

        let _ = fs::remove_file(path);
    }

    #[test]
    fn sqlite_backup_and_restore_preserve_the_snapshot() {
        let path = env::temp_dir().join(format!(
            "objective-oxide-backup-restore-{}.sqlite",
            now_epoch_ms()
        ));
        let database = database_open(&format!("sqlite://{}", path.display())).unwrap();
        database_execute(
            &database,
            "CREATE TABLE notes (id INTEGER PRIMARY KEY, body TEXT NOT NULL)",
            "[]",
        )
        .unwrap();
        database_execute(
            &database,
            "INSERT INTO notes (body) VALUES (?1)",
            "[\"before\"]",
        )
        .unwrap();
        let backup_name = format!("commerce-backup-{}", now_epoch_ms());
        let backup_path = database_backup_path(&backup_name).unwrap();
        let _ = fs::remove_file(&backup_path);

        assert_eq!(
            database_backup(&database, &backup_name).unwrap(),
            backup_path.to_string_lossy()
        );
        database_execute(
            &database,
            "INSERT INTO notes (body) VALUES (?1)",
            "[\"after\"]",
        )
        .unwrap();
        assert_eq!(
            database_query(&database, "SELECT body FROM notes ORDER BY id", "[]").unwrap(),
            r#"[{"body":"before"},{"body":"after"}]"#
        );

        assert!(database_restore(&database, &backup_name).unwrap());
        assert_eq!(
            database_query(&database, "SELECT body FROM notes ORDER BY id", "[]").unwrap(),
            r#"[{"body":"before"}]"#
        );
        assert!(database_backup_path("../outside").is_err());

        let _ = fs::remove_file(path);
        let _ = fs::remove_file(backup_path);
    }

    #[test]
    fn compiler_typechecks_database_backup_and_restore_messages() {
        let source = r#"
            fn main() {
                let db = Database.open("sqlite://build/store.sqlite");
                let path = [db backup: "commerce_001"];
                let restored = [db restore: "commerce_001"];
                println(path);
                println(restored);
            }
        "#;

        assert_eq!(
            compiler_typecheck_for_host(source).unwrap(),
            "type-ok functions=1 classes=0 protocols=0"
        );
    }

    #[test]
    fn payment_event_records_are_idempotent_per_provider() {
        let path = env::temp_dir().join(format!(
            "objective-oxide-payment-event-{}.sqlite",
            now_epoch_ms()
        ));
        let database = database_open(&format!("sqlite://{}", path.display())).unwrap();
        database_migrate(
            &database,
            "001-commerce",
            include_str!("../../../migrations/001-commerce.sql"),
        )
        .unwrap();
        database_execute(
            &database,
            "INSERT INTO orders (id, status, currency, subtotal_cents, total_cents, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            "[\"o-1\",\"awaiting_payment\",\"USD\",100,100,1,1]",
        )
        .unwrap();
        assert!(
            database_record_payment_event(
                &database,
                "evt-1",
                "payment-test",
                "o-1",
                "payment.paid",
                "{\"id\":\"evt-1\"}"
            )
            .unwrap()
        );
        assert!(
            !database_record_payment_event(
                &database,
                "evt-1",
                "payment-test",
                "o-1",
                "payment.paid",
                "{\"id\":\"evt-1\"}"
            )
            .unwrap()
        );
        assert!(
            database_record_payment_event(
                &database,
                "evt-1",
                "other-provider",
                "o-1",
                "payment.paid",
                "{\"id\":\"evt-1\"}"
            )
            .unwrap()
        );
        let _ = fs::remove_file(path);
    }

    #[test]
    fn payment_finalization_is_atomic_and_replay_safe() {
        let path = env::temp_dir().join(format!(
            "objective-oxide-finalize-{}.sqlite",
            now_epoch_ms()
        ));
        let database = database_open(&format!("sqlite://{}", path.display())).unwrap();
        database_migrate(
            &database,
            "001-commerce",
            include_str!("../../../migrations/001-commerce.sql"),
        )
        .unwrap();
        database_execute(&database, "INSERT INTO products (id, sku, name, price_cents, currency, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)", "[\"p-1\",\"SKU-1\",\"Hat\",2500,\"USD\",1,1]").unwrap();
        database_execute(&database, "INSERT INTO inventory (product_id, available_quantity, updated_at) VALUES (?1, ?2, ?3)", "[\"p-1\",2,1]").unwrap();
        database_execute(&database, "INSERT INTO orders (id, status, currency, subtotal_cents, total_cents, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)", "[\"o-1\",\"awaiting_payment\",\"USD\",100,100,1,1]").unwrap();
        assert!(
            database_reserve_inventory(&database, "o-1", "p-1", 2, unix_time_ms() as i64 + 60_000)
                .unwrap()
        );
        assert!(
            database_finalize_payment(
                &database,
                "evt-1",
                "payment-test",
                "o-1",
                "payment.paid",
                "{\"id\":\"evt-1\"}"
            )
            .unwrap()
        );
        assert!(
            !database_finalize_payment(
                &database,
                "evt-1",
                "payment-test",
                "o-1",
                "payment.paid",
                "{\"id\":\"evt-1\"}"
            )
            .unwrap()
        );
        assert!(
            database_query(
                &database,
                "SELECT status FROM orders WHERE id = ?1",
                "[\"o-1\"]"
            )
            .unwrap()
            .contains("paid")
        );
        assert!(
            database_query(
                &database,
                "SELECT available_quantity, reserved_quantity FROM inventory WHERE product_id = ?1",
                "[\"p-1\"]"
            )
            .unwrap()
            .contains("0")
        );
        let _ = fs::remove_file(path);
    }

    #[test]
    fn payment_finalization_requires_the_bound_provider() {
        let path = env::temp_dir().join(format!(
            "objective-oxide-payment-provider-{}.sqlite",
            now_epoch_ms()
        ));
        let database = database_open(&format!("sqlite://{}", path.display())).unwrap();
        database_migrate(
            &database,
            "001-commerce",
            include_str!("../../../migrations/001-commerce.sql"),
        )
        .unwrap();
        database_execute(
            &database,
            "INSERT INTO orders (id, status, currency, subtotal_cents, total_cents, payment_provider, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            "[\"o-provider\",\"awaiting_payment\",\"USD\",100,100,\"provider-a\",1,1]",
        )
        .unwrap();

        assert!(
            database_finalize_payment(
                &database,
                "evt-wrong-provider",
                "provider-b",
                "o-provider",
                "payment.paid",
                "{\"id\":\"evt-wrong-provider\"}",
            )
            .is_err()
        );
        assert_eq!(
            database_query(
                &database,
                "SELECT event_id FROM payment_events WHERE order_id = ?1",
                "[\"o-provider\"]",
            )
            .unwrap(),
            "[]"
        );
        assert!(
            database_finalize_payment(
                &database,
                "evt-right-provider",
                "provider-a",
                "o-provider",
                "payment.paid",
                "{\"id\":\"evt-right-provider\"}",
            )
            .unwrap()
        );

        let _ = fs::remove_file(path);
    }

    #[test]
    fn commerce_webhook_example_verifies_signatures_and_is_replay_safe() {
        let path = env::temp_dir().join(format!(
            "objective-oxide-commerce-webhook-{}.sqlite",
            now_epoch_ms()
        ));
        let database = database_open(&format!("sqlite://{}", path.display())).unwrap();
        database_migrate(
            &database,
            "001-commerce",
            include_str!("../../../migrations/001-commerce.sql"),
        )
        .unwrap();
        database_execute(
            &database,
            "INSERT INTO orders (id, status, currency, subtotal_cents, total_cents, payment_provider, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            "[\"order-commerce\",\"awaiting_payment\",\"USD\",2599,2599,\"provider-test\",1,1]",
        )
        .unwrap();

        let source = include_str!("../../../examples/commerce-webhook.oox");
        assert!(compiler_typecheck_for_host(source).is_ok());
        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        let secret = "0123456789abcdef0123456789abcdef";
        let mut options = RuntimeOptions::default();
        options.settings.insert(
            "database.primary".to_string(),
            format!("sqlite://{}", path.display()),
        );
        options
            .settings
            .insert("payment.webhook_secret".to_string(), secret.to_string());
        let mut runtime = Runtime::with_options(&program, options);
        let body =
            r#"{"eventId":"evt-commerce","orderId":"order-commerce","provider":"provider-test"}"#;
        let timestamp = unix_time_ms();
        let signature = base64_url_encode(&session_signature(secret, body.as_bytes()).unwrap());
        let headers = HashMap::from([
            ("x-provider-signature".to_string(), signature),
            ("x-provider-timestamp".to_string(), timestamp.to_string()),
        ]);

        let accepted = runtime
            .route_response(
                "paymentWebhook",
                "POST".to_string(),
                "/webhooks/payment".to_string(),
                body.to_string(),
                headers.clone(),
            )
            .unwrap();
        assert_eq!(accepted.status, 200);
        assert_eq!(response_text(&accepted).unwrap(), r#"{"ok":true}"#);

        let replayed = runtime
            .route_response(
                "paymentWebhook",
                "POST".to_string(),
                "/webhooks/payment".to_string(),
                body.to_string(),
                headers,
            )
            .unwrap();
        assert_eq!(replayed.status, 200);
        assert_eq!(
            response_text(&replayed).unwrap(),
            r#"{"ok":true,"replayed":true}"#
        );

        let rejected = runtime
            .route_response(
                "paymentWebhook",
                "POST".to_string(),
                "/webhooks/payment".to_string(),
                body.to_string(),
                HashMap::from([
                    ("x-provider-signature".to_string(), "invalid".to_string()),
                    ("x-provider-timestamp".to_string(), timestamp.to_string()),
                ]),
            )
            .unwrap();
        assert_eq!(rejected.status, 401);
        assert_eq!(
            database_query(
                &database,
                "SELECT status FROM orders WHERE id = ?1",
                "[\"order-commerce\"]",
            )
            .unwrap(),
            r#"[{"status":"paid"}]"#
        );

        let _ = fs::remove_file(path);
    }

    #[test]
    fn commerce_catalog_and_order_routes_bind_customer_identity() {
        let path = env::temp_dir().join(format!(
            "objective-oxide-commerce-storefront-{}.sqlite",
            now_epoch_ms()
        ));
        let database = database_open(&format!("sqlite://{}", path.display())).unwrap();
        database_migrate(
            &database,
            "001-commerce",
            include_str!("../../../migrations/001-commerce.sql"),
        )
        .unwrap();
        database_execute(
            &database,
            "INSERT INTO products (id, sku, name, price_cents, currency, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            "[\"product-storefront\",\"SKU-STOREFRONT\",\"Storefront Item\",2599,\"USD\",1,1]",
        )
        .unwrap();
        database_execute(
            &database,
            "INSERT INTO inventory (product_id, available_quantity, updated_at) VALUES (?1, ?2, ?3)",
            "[\"product-storefront\",3,1]",
        )
        .unwrap();
        database_execute(
            &database,
            "INSERT INTO orders (id, customer_id, status, currency, subtotal_cents, total_cents, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            "[\"order-owned\",\"buyer-owned\",\"draft\",\"USD\",2599,2599,1,1]",
        )
        .unwrap();

        let source = include_str!("../../../examples/commerce-webhook.oox");
        assert!(compiler_typecheck_for_host(source).is_ok());
        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        let secret = "0123456789abcdef0123456789abcdef";
        let mut options = RuntimeOptions::default();
        options.settings.insert(
            "database.primary".to_string(),
            format!("sqlite://{}", path.display()),
        );
        options
            .settings
            .insert("session.secret".to_string(), secret.to_string());
        let mut runtime = Runtime::with_options(&program, options);

        let catalog = runtime
            .route_response(
                "catalog",
                "GET".to_string(),
                "/catalog".to_string(),
                String::new(),
                HashMap::new(),
            )
            .unwrap();
        assert_eq!(catalog.status, 200);
        assert!(response_text(&catalog).unwrap().contains("Storefront Item"));

        let owned_session = issue_session_token(secret, "buyer-owned", 60_000).unwrap();
        let owned = runtime
            .route_response(
                "order",
                "GET".to_string(),
                "/orders?id=order-owned".to_string(),
                String::new(),
                HashMap::from([("cookie".to_string(), format!("session={owned_session}"))]),
            )
            .unwrap();
        assert_eq!(owned.status, 200);
        assert!(response_text(&owned).unwrap().contains("order-owned"));

        let other_session = issue_session_token(secret, "buyer-other", 60_000).unwrap();
        let hidden = runtime
            .route_response(
                "order",
                "GET".to_string(),
                "/orders?id=order-owned".to_string(),
                String::new(),
                HashMap::from([("cookie".to_string(), format!("session={other_session}"))]),
            )
            .unwrap();
        assert_eq!(hidden.status, 200);
        assert_eq!(response_text(&hidden).unwrap(), "[]");

        let csrf = issue_csrf_token(secret, &owned_session, 60_000).unwrap();
        let added = runtime
            .route_response(
                "addCartItem",
                "POST".to_string(),
                "/cart/items".to_string(),
                format!("csrf={csrf}&productId=product-storefront&quantity=2"),
                HashMap::from([("cookie".to_string(), format!("session={owned_session}"))]),
            )
            .unwrap();
        assert_eq!(added.status, 200);
        assert!(response_text(&added).unwrap().contains("Storefront Item"));

        let increased = runtime
            .route_response(
                "addCartItem",
                "POST".to_string(),
                "/cart/items".to_string(),
                format!("csrf={csrf}&productId=product-storefront&quantity=3"),
                HashMap::from([("cookie".to_string(), format!("session={owned_session}"))]),
            )
            .unwrap();
        assert_eq!(increased.status, 200);
        assert_eq!(
            database_query(
                &database,
                "SELECT quantity, unit_price_cents FROM cart_items WHERE cart_id = ?1 AND product_id = ?2",
                "[\"cart-buyer-owned\",\"product-storefront\"]",
            )
            .unwrap(),
            r#"[{"quantity":5,"unit_price_cents":2599}]"#
        );

        let owned_cart = runtime
            .route_response(
                "cart",
                "GET".to_string(),
                "/cart".to_string(),
                String::new(),
                HashMap::from([("cookie".to_string(), format!("session={owned_session}"))]),
            )
            .unwrap();
        assert_eq!(owned_cart.status, 200);
        assert!(
            response_text(&owned_cart)
                .unwrap()
                .contains("\"quantity\":5")
        );

        let other_cart = runtime
            .route_response(
                "cart",
                "GET".to_string(),
                "/cart".to_string(),
                String::new(),
                HashMap::from([("cookie".to_string(), format!("session={other_session}"))]),
            )
            .unwrap();
        assert_eq!(other_cart.status, 200);
        assert_eq!(response_text(&other_cart).unwrap(), "[]");

        let rejected_quantity = runtime
            .route_response(
                "addCartItem",
                "POST".to_string(),
                "/cart/items".to_string(),
                format!("csrf={csrf}&productId=product-storefront&quantity=0"),
                HashMap::from([("cookie".to_string(), format!("session={owned_session}"))]),
            )
            .unwrap();
        assert_eq!(rejected_quantity.status, 400);
        assert_eq!(
            response_text(&rejected_quantity).unwrap(),
            r#"{"error":"quantity must be greater than zero"}"#
        );

        let malformed_quantity = runtime
            .route_response(
                "addCartItem",
                "POST".to_string(),
                "/cart/items".to_string(),
                format!("csrf={csrf}&productId=product-storefront&quantity=not-a-number"),
                HashMap::from([("cookie".to_string(), format!("session={owned_session}"))]),
            )
            .unwrap();
        assert_eq!(malformed_quantity.status, 400);
        assert_eq!(
            response_text(&malformed_quantity).unwrap(),
            r#"{"error":"quantity must be greater than zero"}"#
        );

        let unavailable_product = runtime
            .route_response(
                "addCartItem",
                "POST".to_string(),
                "/cart/items".to_string(),
                format!("csrf={csrf}&productId=product-missing&quantity=1"),
                HashMap::from([("cookie".to_string(), format!("session={owned_session}"))]),
            )
            .unwrap();
        assert_eq!(unavailable_product.status, 404);
        assert_eq!(
            response_text(&unavailable_product).unwrap(),
            r#"{"error":"product is unavailable"}"#
        );
        assert_eq!(
            database_query(
                &database,
                "SELECT quantity, unit_price_cents FROM cart_items WHERE cart_id = ?1 AND product_id = ?2",
                "[\"cart-buyer-owned\",\"product-storefront\"]",
            )
            .unwrap(),
            r#"[{"quantity":5,"unit_price_cents":2599}]"#
        );

        let _ = fs::remove_file(path);
    }

    #[test]
    fn commerce_checkout_rejects_invalid_csrf_before_provider_access() {
        let source = include_str!("../../../examples/commerce-webhook.oox");
        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        let mut options = RuntimeOptions::default();
        options.settings.insert(
            "session.secret".to_string(),
            "0123456789abcdef0123456789abcdef".to_string(),
        );
        let mut runtime = Runtime::with_options(&program, options);

        let response = runtime
            .route_response(
                "checkout",
                "POST".to_string(),
                "/checkout".to_string(),
                "csrf=invalid&orderId=order-1&amount=2599".to_string(),
                HashMap::new(),
            )
            .unwrap();

        assert_eq!(response.status, 403);
        assert_eq!(
            response_text(&response).unwrap(),
            r#"{"error":"invalid request token"}"#
        );
    }

    #[test]
    fn refund_finalization_is_atomic_and_replay_safe() {
        let path =
            env::temp_dir().join(format!("objective-oxide-refund-{}.sqlite", now_epoch_ms()));
        let database = database_open(&format!("sqlite://{}", path.display())).unwrap();
        database_migrate(
            &database,
            "001-commerce",
            include_str!("../../../migrations/001-commerce.sql"),
        )
        .unwrap();
        database_execute(&database, "INSERT INTO orders (id, status, currency, subtotal_cents, total_cents, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)", "[\"o-refund\",\"paid\",\"USD\",100,100,1,1]").unwrap();

        assert!(
            database_finalize_refund(
                &database,
                "evt-refund-1",
                "payment-test",
                "o-refund",
                "payment.refunded",
                "{\"id\":\"evt-refund-1\"}"
            )
            .unwrap()
        );
        assert!(
            !database_finalize_refund(
                &database,
                "evt-refund-1",
                "payment-test",
                "o-refund",
                "payment.refunded",
                "{\"id\":\"evt-refund-1\"}"
            )
            .unwrap()
        );
        assert!(
            database_query(
                &database,
                "SELECT status FROM orders WHERE id = ?1",
                "[\"o-refund\"]"
            )
            .unwrap()
            .contains("refunded")
        );
        assert!(
            database_finalize_refund(
                &database,
                "evt-refund-2",
                "payment-test",
                "o-refund",
                "payment.paid",
                "{\"id\":\"evt-refund-2\"}"
            )
            .is_err()
        );
        let _ = fs::remove_file(path);
    }

    #[test]
    fn refund_finalization_requires_the_bound_provider() {
        let path = env::temp_dir().join(format!(
            "objective-oxide-refund-provider-{}.sqlite",
            now_epoch_ms()
        ));
        let database = database_open(&format!("sqlite://{}", path.display())).unwrap();
        database_migrate(
            &database,
            "001-commerce",
            include_str!("../../../migrations/001-commerce.sql"),
        )
        .unwrap();
        database_execute(
            &database,
            "INSERT INTO orders (id, status, currency, subtotal_cents, total_cents, payment_provider, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            "[\"o-refund-provider\",\"paid\",\"USD\",100,100,\"provider-a\",1,1]",
        )
        .unwrap();

        assert!(
            database_finalize_refund(
                &database,
                "evt-wrong-refund-provider",
                "provider-b",
                "o-refund-provider",
                "payment.refunded",
                "{\"id\":\"evt-wrong-refund-provider\"}",
            )
            .is_err()
        );
        assert_eq!(
            database_query(
                &database,
                "SELECT event_id FROM payment_events WHERE order_id = ?1",
                "[\"o-refund-provider\"]",
            )
            .unwrap(),
            "[]"
        );
        assert!(
            database_finalize_refund(
                &database,
                "evt-right-refund-provider",
                "provider-a",
                "o-refund-provider",
                "payment.refunded",
                "{\"id\":\"evt-right-refund-provider\"}",
            )
            .unwrap()
        );

        let _ = fs::remove_file(path);
    }

    #[test]
    fn compiler_typechecks_verified_refund_finalization_calls() {
        let source = r#"
            fn main() {
                let db = Database.open("sqlite://build/store.db");
                let applied = [db finalizeRefund: "evt-refund-1" provider: "payment-test" order: "o-1" event: "payment.refunded" payload: "{\"id\":\"evt-refund-1\"}"];
                println(applied);
            }
        "#;
        assert!(compiler_typecheck_for_host(source).is_ok());
    }

    #[test]
    fn runtime_errors_include_call_stack() {
        let source = r#"
            fn explode() {
                missing();
            }

            fn wrapper() {
                explode();
            }

            fn main() {
                wrapper();
            }
        "#;
        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        let mut runtime = Runtime::new(&program);

        let error = runtime.run_main().unwrap_err().render();

        assert!(error.contains("unknown function `missing`"));
        assert!(error.contains("  at main()"));
        assert!(error.contains("  at wrapper()"));
        assert!(error.contains("  at explode()"));
    }

    #[test]
    fn route_runtime_errors_include_handler_stack() {
        let source = r#"
            fn fail(request: Request) -> Response {
                missing();
                return Response.text("never");
            }
        "#;
        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        let mut runtime = Runtime::new(&program);

        let error = runtime
            .route_response(
                "fail",
                "GET".to_string(),
                "/fail".to_string(),
                String::new(),
                HashMap::new(),
            )
            .unwrap_err()
            .render();

        assert!(error.contains("unknown function `missing`"));
        assert!(error.contains("  at fail()"));
    }

    #[test]
    fn public_internal_error_response_hides_route_failure_details() {
        let response = internal_server_error_response();

        assert_eq!(response.status, 500);
        assert_eq!(response.content_type, "application/json");
        assert_eq!(
            response_text(&response).unwrap(),
            r#"{"error":"internal server error"}"#
        );
        assert!(!response_text(&response).unwrap().contains("session.secret"));
    }

    #[test]
    fn compiler_rejects_unknown_function_parameter_type() {
        let source = r#"
            fn greet(name: UnknownName) {
                println("hi");
            }

            fn main() {}
        "#;

        assert_eq!(
            compiler_typecheck_for_host(source).unwrap_err(),
            "unknown type `UnknownName`"
        );
    }

    #[test]
    fn compiler_file_diagnostic_reports_parse_stage_and_location() {
        let source = r#"
            fn main() {
                println("missing semicolon")
            }
        "#;

        assert_eq!(
            compiler_typecheck_file_for_host("examples/bad.oox", source).unwrap_err(),
            "examples/bad.oox:4:13: parse error: expected `;`"
        );
    }

    #[test]
    fn compiler_file_diagnostic_reports_typecheck_stage() {
        let source = r#"
            fn main() {
                missing();
            }
        "#;

        assert_eq!(
            compiler_typecheck_file_for_host("examples/bad.oox", source).unwrap_err(),
            "examples/bad.oox:3:17: typecheck error: unknown function `missing`"
        );
    }

    #[test]
    fn compiler_file_diagnostic_reports_unknown_binding_location() {
        let source = r#"
            fn main() {
                println(title);
            }
        "#;

        assert_eq!(
            compiler_typecheck_file_for_host("examples/bad.oox", source).unwrap_err(),
            "examples/bad.oox:3:25: typecheck error: unknown binding `title`"
        );
    }

    #[test]
    fn compiler_typechecks_result_ok_return() {
        let source = r#"
            fn load() -> Result<String, IOError> {
                return Result.ok("loaded");
            }

            fn main() {}
        "#;

        assert_eq!(
            compiler_typecheck_for_host(source).unwrap(),
            "type-ok functions=2 classes=0 protocols=0"
        );
    }

    #[test]
    fn compiler_typechecks_result_err_return() {
        let source = r#"
            fn load() -> Result<String, String> {
                return Result.err("missing");
            }

            fn main() {}
        "#;

        assert_eq!(
            compiler_typecheck_for_host(source).unwrap(),
            "type-ok functions=2 classes=0 protocols=0"
        );
    }

    #[test]
    fn result_values_branch_and_extract_typed_values_at_runtime() {
        let source = r#"
            fn main() {
                let ready = Result.ok("ready");
                let missing = Result.err("missing");
                println([ready isOk]);
                println([ready valueOr: "fallback"]);
                println([missing isErr]);
                println([missing errorOr: "fallback"]);
            }
        "#;

        assert_eq!(
            compiler_typecheck_for_host(source).unwrap(),
            "type-ok functions=1 classes=0 protocols=0"
        );

        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        let mut runtime = Runtime::new(&program);
        runtime.run_main().unwrap();

        assert_eq!(runtime.output, vec!["true", "ready", "true", "missing"]);
    }

    #[test]
    fn try_let_unwraps_success_and_propagates_error_results() {
        let source = r#"
            fn load(ready: Bool) -> Result<String, String> {
                if ready {
                    return Result.ok("ready");
                }
                return Result.err("missing");
            }

            fn display(ready: Bool) -> Result<String, String> {
                let title = try load(ready);
                println(title);
                return Result.ok(title);
            }

            fn main() {
                let ready = display(true);
                println([ready valueOr: "fallback"]);
                let missing = display(false);
                println([missing errorOr: "fallback"]);
            }
        "#;

        assert_eq!(
            compiler_typecheck_for_host(source).unwrap(),
            "type-ok functions=3 classes=0 protocols=0"
        );

        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        let mut runtime = Runtime::new(&program);
        runtime.run_main().unwrap();

        assert_eq!(runtime.output, vec!["ready", "ready", "missing"]);
    }

    #[test]
    fn bytecode_vm_executes_result_branches_and_try_propagation() {
        let source = r#"
            fn load(ready: Bool) -> Result<String, String> {
                if ready {
                    return Result.ok("ready");
                }
                return Result.err("missing");
            }

            fn render(ready: Bool) -> Result<String, String> {
                let title = try load(ready);
                return Result.ok(title);
            }

            fn main() {
                let ready = render(true);
                println([ready valueOr: "fallback"]);
                let missing = render(false);
                println([missing errorOr: "fallback"]);
            }
        "#;

        let bytecode = compiler_bytecode_for_host(source).unwrap();

        assert_eq!(
            execute_bytecode_for_host(&bytecode).unwrap(),
            vec!["ready", "missing"]
        );
    }

    #[test]
    fn bytecode_vm_exposes_config_and_file_host_calls() {
        let source = r#"
            fn main() {
                println(Config.get("compiler.input"));
                Config.set("compiler.input", "../../examples/hello.oox");
                println(Config.get("compiler.input"));
                println(File.exists(Config.get("compiler.input")));
            }
        "#;
        let bytecode = compiler_bytecode_for_host(source).unwrap();
        let mut settings = HashMap::new();
        settings.insert(
            "compiler.input".to_string(),
            "examples/missing.oox".to_string(),
        );

        assert_eq!(
            execute_bytecode_for_host_with_settings(&bytecode, settings).unwrap(),
            vec!["examples/missing.oox", "../../examples/hello.oox", "true"]
        );
    }

    #[test]
    fn bytecode_vm_dispatches_model_availability_through_api_routes() {
        let bytecode = r#"
entry main
fn models
param request
call Model.available 0
call Response.text 1
return_value
end
fn main
call Api.new 0
store_local app
push_string "/models"
push_function models
send_local app get:use: 2
pop
load_local app
return_value
end
"#;
        let mut settings = HashMap::new();
        settings.insert("model.vision".to_string(), "ollama://llava:13b".to_string());
        settings.insert(
            "model.fast".to_string(),
            "ollama://llama3.2:latest".to_string(),
        );
        settings.insert(
            "model.image".to_string(),
            "diffusion://onnx/models/sdxl".to_string(),
        );

        let mut vm = BytecodeVm::parse(bytecode, settings).unwrap();
        let BytecodeValue::Api(api) = vm.call("main", Vec::new()).unwrap() else {
            panic!("main did not return an API value");
        };
        assert_eq!(
            vm.invoke_api_route(
                &api,
                BytecodeRequestValue {
                    method: "GET".to_string(),
                    path: "/models".to_string(),
                    ..BytecodeRequestValue::default()
                },
            )
            .unwrap(),
            BytecodeResponseValue {
                status: 200,
                content_type: "text/plain; charset=utf-8".to_string(),
                body: "fast,vision".to_string(),
                cookies: Vec::new(),
            }
        );
    }

    #[test]
    fn bytecode_vm_runs_compiled_model_jobs_against_a_ready_registry() {
        let _guard = job_store_test_lock();
        let listener = match TcpListener::bind("127.0.0.1:0") {
            Ok(listener) => listener,
            Err(error) if error.kind() == std::io::ErrorKind::PermissionDenied => return,
            Err(error) => panic!("failed to bind mock Ollama registry: {error}"),
        };
        let endpoint = listener.local_addr().unwrap().to_string();
        let registry = format!(
            r#"{{"models":[{{"name":"llama3.2:latest","digest":"{}"}},{{"name":"nomic-embed-text:latest","digest":"{}"}}]}}"#,
            "a".repeat(64),
            "b".repeat(64)
        );
        let server = thread::spawn(move || {
            for _ in 0..4 {
                let (mut stream, _) = listener.accept().unwrap();
                let request = read_http_request(&mut stream, MAX_REQUEST_BYTES).unwrap();
                let body = if request.starts_with("GET /api/tags ") {
                    registry.clone()
                } else if request.starts_with("POST /api/generate ") {
                    r#"{"response":"done"}"#.to_string()
                } else if request.starts_with("POST /api/embeddings ") {
                    r#"{"embedding":[0.1,2]}"#.to_string()
                } else {
                    panic!("unexpected mock Ollama request: {request}");
                };
                write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    body.len(),
                    body
                )
                .unwrap();
                stream.flush().unwrap();
                thread::sleep(Duration::from_millis(10));
            }
        });

        let bytecode = compiler_bytecode_for_host(
            r#"
            fn notify(job: Job<String>) {
                println([job status]);
            }

            fn main() {
                let textModel = Model.require("fast");
                let textJob = [textModel completeJob: "hello"];
                [textJob onComplete: notify];
                println(Job.progress([textJob id]));
                println(Job.stage([textJob id]));
                println(Job.await([textJob id]));
                println(Job.progress([textJob id]));
                println(Job.stage([textJob id]));
                println(Job.result([textJob id]));
                println(Job.json([textJob id]));
                let embedModel = EmbeddingModel.require("embed");
                let embedJob = [embedModel embedJob: "Objective Oxide"];
                println(Job.await([embedJob id]));
                println(Job.result([embedJob id]));
                println(Job.json([embedJob id]));
            }
        "#,
        )
        .unwrap();
        let mut settings = HashMap::new();
        settings.insert("model.endpoint".to_string(), endpoint);
        settings.insert(
            "model.fast".to_string(),
            "ollama://llama3.2:latest".to_string(),
        );
        settings.insert(
            "model.embed".to_string(),
            "embedding://ollama/nomic-embed-text".to_string(),
        );

        let output = execute_bytecode_for_host_with_settings(&bytecode, settings).unwrap();
        let expected = [
            "0",
            "queued",
            "complete",
            "complete",
            "100",
            "finished",
            r#"{"text":"done","model":"llama3.2:latest","backend":"ollama-text"}"#,
            "complete",
            r#"{"embedding":[0.1,2],"model":"nomic-embed-text","backend":"ollama-embedding"}"#,
        ]
        .into_iter()
        .map(str::to_string)
        .collect::<Vec<_>>();
        assert_eq!(output[..7], expected[..7]);
        let job_json = &output[7];
        let text_job_id = extract_json_number_field(job_json, "id").unwrap() as u64;
        assert_eq!(
            extract_json_string_field(job_json, "name"),
            Some("text-completion".to_string())
        );
        assert_eq!(
            extract_json_string_field(job_json, "status"),
            Some("complete".to_string())
        );
        assert_eq!(extract_json_number_field(job_json, "progress"), Some(100));
        assert_eq!(
            extract_json_string_field(job_json, "stage"),
            Some("finished".to_string())
        );
        assert_eq!(
            extract_json_string_field(job_json, "result"),
            Some(output[6].clone())
        );
        assert!(
            extract_json_number_field(job_json, "updatedAt").unwrap()
                >= extract_json_number_field(job_json, "createdAt").unwrap()
        );
        let embed_job_id = extract_json_number_field(&output[10], "id").unwrap() as u64;
        server.join().unwrap();
        let _ = fs::remove_file(job_store_path(text_job_id));
        let _ = fs::remove_file(job_store_path(embed_job_id));
    }

    #[test]
    fn bytecode_vm_cancel_removes_queued_model_work() {
        let _guard = job_store_test_lock();
        let listener = match TcpListener::bind("127.0.0.1:0") {
            Ok(listener) => listener,
            Err(error) if error.kind() == std::io::ErrorKind::PermissionDenied => return,
            Err(error) => panic!("failed to bind mock Ollama registry: {error}"),
        };
        let endpoint = listener.local_addr().unwrap().to_string();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let request = read_http_request(&mut stream, MAX_REQUEST_BYTES).unwrap();
            assert!(request.starts_with("GET /api/tags "));
            let body = format!(
                r#"{{"models":[{{"name":"llama3.2:latest","digest":"{}"}}]}}"#,
                "a".repeat(64)
            );
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            )
            .unwrap();
            stream.flush().unwrap();
        });

        let bytecode = compiler_bytecode_for_host(
            r#"
            fn main() {
                let model = Model.require("fast");
                let job = [model completeJob: "hello"];
                let id = [job id];
                println(Job.cancel(id));
                println(Job.await(id));
                println(Job.json(id));
            }
        "#,
        )
        .unwrap();
        let mut settings = HashMap::new();
        settings.insert("model.endpoint".to_string(), endpoint);
        settings.insert(
            "model.fast".to_string(),
            "ollama://llama3.2:latest".to_string(),
        );

        let output = execute_bytecode_for_host_with_settings(&bytecode, settings).unwrap();

        assert_eq!(output[0], "canceled");
        assert_eq!(output[1], "canceled");
        assert_eq!(
            extract_json_string_field(&output[2], "status"),
            Some("canceled".to_string())
        );
        assert_eq!(
            extract_json_string_field(&output[2], "stage"),
            Some("canceled".to_string())
        );
        let job_id = extract_json_number_field(&output[2], "id").unwrap() as u64;
        server.join().unwrap();
        let _ = fs::remove_file(job_store_path(job_id));
    }

    #[test]
    fn bytecode_vm_persists_and_completes_model_jobs_without_await() {
        let _guard = job_store_test_lock();
        let listener = match TcpListener::bind("127.0.0.1:0") {
            Ok(listener) => listener,
            Err(error) if error.kind() == std::io::ErrorKind::PermissionDenied => return,
            Err(error) => panic!("failed to bind mock Ollama registry: {error}"),
        };
        let endpoint = listener.local_addr().unwrap().to_string();
        let server = thread::spawn(move || {
            for _ in 0..2 {
                let (mut stream, _) = listener.accept().unwrap();
                let request = read_http_request(&mut stream, MAX_REQUEST_BYTES).unwrap();
                let body = if request.starts_with("GET /api/tags ") {
                    format!(
                        r#"{{"models":[{{"name":"llama3.2:latest","digest":"{}"}}]}}"#,
                        "a".repeat(64)
                    )
                } else if request.starts_with("POST /api/generate ") {
                    r#"{"response":"background"}"#.to_string()
                } else {
                    panic!("unexpected mock Ollama request: {request}");
                };
                write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    body.len(),
                    body
                )
                .unwrap();
                stream.flush().unwrap();
            }
        });

        let bytecode = compiler_bytecode_for_host(
            r#"
            fn main() {
                let model = Model.require("fast");
                let job = [model completeJob: "hello"];
                println([job id]);
            }
        "#,
        )
        .unwrap();
        let mut settings = HashMap::new();
        settings.insert("model.endpoint".to_string(), endpoint);
        settings.insert(
            "model.fast".to_string(),
            "ollama://llama3.2:latest".to_string(),
        );
        let mut vm = BytecodeVm::parse(&bytecode, settings).unwrap();
        vm.call("main", Vec::new()).unwrap();
        let job_id = vm.output[0].parse::<u64>().unwrap();

        let started = Instant::now();
        let completed = loop {
            if let Some(job) = load_job(job_id).unwrap() {
                if job_is_terminal(&job.status) {
                    break job;
                }
            }
            assert!(started.elapsed() < Duration::from_secs(3));
            thread::sleep(Duration::from_millis(25));
        };

        assert_eq!(completed.status, JobStatus::Complete);
        assert_eq!(
            completed.result,
            Some(
                r#"{"text":"background","model":"llama3.2:latest","backend":"ollama-text"}"#
                    .to_string()
            )
        );
        server.join().unwrap();
        let _ = fs::remove_file(job_store_path(job_id));
    }

    #[test]
    fn bytecode_vm_database_calls_bind_parameters_and_close_state() {
        let path = env::temp_dir().join(format!(
            "objective-oxide-bytecode-db-{}.sqlite",
            now_epoch_ms()
        ));
        let locator = format!("sqlite://{}", path.display());
        let source = format!(
            r#"
                fn main() {{
                    let db = Database.open("{locator}");
                    [db execute: "CREATE TABLE notes (id INTEGER PRIMARY KEY, body TEXT NOT NULL)" parameters: "[]"];
                    [db execute: "INSERT INTO notes (id, body) VALUES (?1, ?2)" parameters: "[1,\"bytecode\"]"];
                    println([db query: "SELECT body FROM notes WHERE id = ?1" parameters: "[1]"]);
                    [db close];
                    [db query: "SELECT body FROM notes" parameters: "[]"];
                }}
            "#
        );
        let bytecode = compiler_bytecode_for_host(&source).unwrap();

        let error = execute_bytecode_for_host(&bytecode).unwrap_err();
        assert!(error.contains("database connection is closed"));
        let _ = fs::remove_file(path);
    }

    #[test]
    fn compiler_bytecode_artifact_compiles_and_runs_imported_programs() {
        std::thread::Builder::new()
            .stack_size(64 * 1024 * 1024)
            .spawn(|| {
                let compiler_source = include_str!("../../../compiler/ooxc.oox");
                let mut parser = Parser::new(compiler_source).unwrap();
                let compiler_program = parser.parse_program().unwrap();
                let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
                let compiler_path = root.join("compiler/ooxc.oox");
                let example_path =
                    root.join("fixtures/compiler-bootstrap-import-function-main.oox");
                let class_example_path = root.join("fixtures/compiler-bootstrap-import-main.oox");
                let cross_file_example_path = root.join("examples/cross-file-main.oox");
                let generic_import_example_path =
                    root.join("fixtures/compiler-bootstrap-import-generic-main.oox");
                let api_example_path = root.join("examples/api.oox");
                let server_example_path = root.join("examples/server.oox");
                let request_server_example_path =
                    root.join("fixtures/compiler-bootstrap-vm-api-request.oox");
                let post_server_example_path =
                    root.join("fixtures/compiler-bootstrap-vm-api-post.oox");
                let response_server_example_path =
                    root.join("fixtures/compiler-bootstrap-vm-api-responses.oox");
                let tools_example_path = root.join("examples/tools.oox");

                let mut bootstrap_settings = HashMap::new();
                bootstrap_settings.insert(
                    "compiler.input".to_string(),
                    compiler_path.to_string_lossy().to_string(),
                );
                bootstrap_settings
                    .insert("compiler.mode".to_string(), "bytecode-value".to_string());
                let mut compiler_runtime = Runtime::with_options(
                    &compiler_program,
                    RuntimeOptions {
                        settings: bootstrap_settings,
                        ..RuntimeOptions::default()
                    }
                    .for_compiler_invocation(),
                );
                let compiler_bytecode = match compiler_runtime.run_main().unwrap() {
                    Value::String(bytecode) => bytecode,
                    value => panic!("compiler returned {value:?} instead of bytecode"),
                };

                let plan_path = env::temp_dir().join(format!(
                    "objective-oxide-compiler-package-plan-{}.ooxpkg",
                    now_epoch_ms()
                ));
                let manifest = format!(
                    "{}{}",
                    "# package metadata\n\n".repeat(512),
                    include_str!("../../../fixtures/compiler-package-plan-mixed.ooxpkg")
                );
                fs::write(&plan_path, manifest).unwrap();
                let plan_settings = HashMap::from([
                    ("compiler.mode".to_string(), "package-plan".to_string()),
                    (
                        "compiler.package".to_string(),
                        plan_path.to_string_lossy().to_string(),
                    ),
                ]);
                let mut planner = Runtime::with_options(
                    &compiler_program,
                    RuntimeOptions {
                        settings: plan_settings.clone(),
                        ..RuntimeOptions::default()
                    }
                    .for_compiler_invocation(),
                );
                let source_plan = planner.run_main();
                let mut plan_vm = BytecodeVm::parse(&compiler_bytecode, plan_settings).unwrap();
                plan_vm.max_call_depth = 256;
                let artifact_plan = plan_vm.call("main", Vec::new());
                fs::remove_file(plan_path).unwrap();
                let expected_plan = "stdlib/core.oox\nsrc/personal-site.oox\ncompiler/ooxc.oox\nexamples/hello.oox\nsites/my personal site.oox";
                assert_eq!(source_plan.unwrap(), Value::String(expected_plan.to_string()));
                assert_eq!(
                    artifact_plan.unwrap(),
                    BytecodeValue::String(expected_plan.to_string())
                );

                let mut artifact_settings = HashMap::new();
                artifact_settings.insert(
                    "compiler.input".to_string(),
                    example_path.to_string_lossy().to_string(),
                );
                artifact_settings.insert("compiler.mode".to_string(), "bytecode-value".to_string());
                let mut compiler_vm =
                    BytecodeVm::parse(&compiler_bytecode, artifact_settings).unwrap();
                compiler_vm.max_call_depth = 256;
                let program_bytecode = match compiler_vm.call("main", Vec::new()).unwrap() {
                    BytecodeValue::String(bytecode) => bytecode,
                    value => panic!(
                        "compiler artifact returned {} instead of bytecode",
                        format_bytecode_value(&value)
                    ),
                };

                assert_eq!(
                    execute_bytecode_for_host(&program_bytecode).unwrap(),
                    vec!["Imported Function"]
                );

                compiler_vm.settings.insert(
                    "compiler.input".to_string(),
                    class_example_path.to_string_lossy().to_string(),
                );
                let class_program_bytecode = match compiler_vm.call("main", Vec::new()).unwrap() {
                    BytecodeValue::String(bytecode) => bytecode,
                    value => panic!(
                        "compiler artifact returned {} instead of bytecode",
                        format_bytecode_value(&value)
                    ),
                };

                assert_eq!(
                    execute_bytecode_for_host(&class_program_bytecode).unwrap(),
                    vec!["Imported"]
                );

                let mut cross_file_settings = HashMap::new();
                cross_file_settings.insert(
                    "compiler.input".to_string(),
                    cross_file_example_path.to_string_lossy().to_string(),
                );
                cross_file_settings
                    .insert("compiler.mode".to_string(), "bytecode-value".to_string());
                let mut cross_file_compiler_vm =
                    BytecodeVm::parse(&compiler_bytecode, cross_file_settings).unwrap();
                cross_file_compiler_vm.max_call_depth = 256;
                let cross_file_program_bytecode =
                    match cross_file_compiler_vm.call("main", Vec::new()).unwrap() {
                        BytecodeValue::String(bytecode) => bytecode,
                        value => panic!(
                            "compiler artifact returned {} instead of bytecode",
                            format_bytecode_value(&value)
                        ),
                    };

                assert_eq!(
                    execute_bytecode_for_host(&cross_file_program_bytecode).unwrap(),
                    vec!["Shared"]
                );

                let mut generic_import_settings = HashMap::new();
                generic_import_settings.insert(
                    "compiler.input".to_string(),
                    generic_import_example_path.to_string_lossy().to_string(),
                );
                generic_import_settings
                    .insert("compiler.mode".to_string(), "bytecode-value".to_string());
                let mut generic_import_compiler_vm =
                    BytecodeVm::parse(&compiler_bytecode, generic_import_settings).unwrap();
                generic_import_compiler_vm.max_call_depth = 256;
                let generic_import_program_bytecode =
                    match generic_import_compiler_vm.call("main", Vec::new()).unwrap() {
                        BytecodeValue::String(bytecode) => bytecode,
                        value => panic!(
                            "compiler artifact returned {} instead of bytecode",
                            format_bytecode_value(&value)
                        ),
                    };

                assert_eq!(
                    execute_bytecode_for_host(&generic_import_program_bytecode).unwrap(),
                    vec!["Imported Generic"]
                );

                let mut api_settings = HashMap::new();
                api_settings.insert(
                    "compiler.input".to_string(),
                    api_example_path.to_string_lossy().to_string(),
                );
                api_settings.insert("compiler.mode".to_string(), "bytecode-value".to_string());
                let mut api_compiler_vm =
                    BytecodeVm::parse(&compiler_bytecode, api_settings).unwrap();
                api_compiler_vm.max_call_depth = 256;
                let api_program_bytecode = match api_compiler_vm.call("main", Vec::new()).unwrap() {
                    BytecodeValue::String(bytecode) => bytecode,
                    value => panic!(
                        "compiler artifact returned {} instead of bytecode",
                        format_bytecode_value(&value)
                    ),
                };

                assert_eq!(
                    execute_bytecode_for_host(&api_program_bytecode).unwrap(),
                    vec!["{\"ok\":true}"]
                );

                let mut server_settings = HashMap::new();
                server_settings.insert(
                    "compiler.input".to_string(),
                    server_example_path.to_string_lossy().to_string(),
                );
                server_settings.insert("compiler.mode".to_string(), "bytecode-value".to_string());
                let mut server_compiler_vm =
                    BytecodeVm::parse(&compiler_bytecode, server_settings).unwrap();
                server_compiler_vm.max_call_depth = 256;
                let server_program_bytecode =
                    match server_compiler_vm.call("main", Vec::new()).unwrap() {
                        BytecodeValue::String(bytecode) => bytecode,
                        value => panic!(
                            "compiler artifact returned {} instead of bytecode",
                            format_bytecode_value(&value)
                        ),
                    };

                assert!(server_program_bytecode.contains("call Api.new 0"));
                assert!(server_program_bytecode.contains("send_local app get:use: 2"));
                assert!(server_program_bytecode.contains("send_local app listen: 1"));
                let mut server_vm =
                    BytecodeVm::parse(&server_program_bytecode, HashMap::new()).unwrap();
                assert_eq!(
                    server_vm.call("main", Vec::new()).unwrap(),
                    BytecodeValue::Unit
                );
                let api = server_vm.latest_api().unwrap();
                assert_eq!(
                    server_vm
                        .invoke_api_route(
                            &api,
                            BytecodeRequestValue {
                                method: "GET".to_string(),
                                path: "/health".to_string(),
                                ..BytecodeRequestValue::default()
                            },
                        )
                        .unwrap(),
                    BytecodeResponseValue {
                        status: 200,
                        content_type: "application/json".to_string(),
                        body: "{\"ok\":true}".to_string(),
                        cookies: Vec::new(),
                    }
                );

                server_compiler_vm.settings.insert(
                    "compiler.input".to_string(),
                    request_server_example_path.to_string_lossy().to_string(),
                );
                let request_server_program_bytecode =
                    match server_compiler_vm.call("main", Vec::new()).unwrap() {
                        BytecodeValue::String(bytecode) => bytecode,
                        value => panic!(
                            "compiler artifact returned {} instead of bytecode",
                            format_bytecode_value(&value)
                        ),
                    };
                assert!(request_server_program_bytecode.contains("send path 0"));
                let mut request_server_vm =
                    BytecodeVm::parse(&request_server_program_bytecode, HashMap::new()).unwrap();
                assert_eq!(
                    request_server_vm.call("main", Vec::new()).unwrap(),
                    BytecodeValue::Unit
                );
                let request_api = request_server_vm.latest_api().unwrap();
                assert_eq!(
                    request_server_vm
                        .invoke_api_route(
                            &request_api,
                            BytecodeRequestValue {
                                method: "GET".to_string(),
                                path: "/echo".to_string(),
                                ..BytecodeRequestValue::default()
                            },
                        )
                        .unwrap(),
                    BytecodeResponseValue {
                        status: 200,
                        content_type: "application/json".to_string(),
                        body: "/echo".to_string(),
                        cookies: Vec::new(),
                    }
                );

                server_compiler_vm.settings.insert(
                    "compiler.input".to_string(),
                    post_server_example_path.to_string_lossy().to_string(),
                );
                let post_server_program_bytecode =
                    match server_compiler_vm.call("main", Vec::new()).unwrap() {
                        BytecodeValue::String(bytecode) => bytecode,
                        value => panic!(
                            "compiler artifact returned {} instead of bytecode",
                            format_bytecode_value(&value)
                        ),
                    };
                assert!(post_server_program_bytecode.contains("send_local app post:use: 2"));
                let mut post_server_vm =
                    BytecodeVm::parse(&post_server_program_bytecode, HashMap::new()).unwrap();
                assert_eq!(
                    post_server_vm.call("main", Vec::new()).unwrap(),
                    BytecodeValue::Unit
                );
                let post_api = post_server_vm.latest_api().unwrap();
                assert_eq!(
                    post_server_vm
                        .invoke_api_route(
                            &post_api,
                            BytecodeRequestValue {
                                method: "POST".to_string(),
                                path: "/echo".to_string(),
                                body: "{\"message\":\"oxide\"}".to_string(),
                                ..BytecodeRequestValue::default()
                            },
                        )
                        .unwrap(),
                    BytecodeResponseValue {
                        status: 201,
                        content_type: "application/json".to_string(),
                        body: "{\"message\":\"oxide\"}".to_string(),
                        cookies: Vec::new(),
                    }
                );

                server_compiler_vm.settings.insert(
                    "compiler.input".to_string(),
                    response_server_example_path.to_string_lossy().to_string(),
                );
                let response_server_program_bytecode =
                    match server_compiler_vm.call("main", Vec::new()).unwrap() {
                        BytecodeValue::String(bytecode) => bytecode,
                        value => panic!(
                            "compiler artifact returned {} instead of bytecode",
                            format_bytecode_value(&value)
                        ),
                    };
                assert!(response_server_program_bytecode.contains("call Response.text 1"));
                assert!(response_server_program_bytecode.contains("call Response.html 1"));
                assert!(response_server_program_bytecode.contains("call Response.file 2"));
                assert!(response_server_program_bytecode.contains("call Response.redirect 1"));
                assert!(response_server_program_bytecode.contains("send withCookie:value: 2"));
                assert!(response_server_program_bytecode.contains("send cookie: 1"));
                assert!(response_server_program_bytecode.contains("send query: 1"));
                assert!(response_server_program_bytecode.contains("send form: 1"));
                assert!(response_server_program_bytecode.contains("send param: 1"));
                assert!(response_server_program_bytecode.contains("send_local app put:use: 2"));
                assert!(response_server_program_bytecode.contains("send_local app patch:use: 2"));
                assert!(response_server_program_bytecode.contains("send_local app delete:use: 2"));
                let mut response_server_vm =
                    BytecodeVm::parse(&response_server_program_bytecode, HashMap::new()).unwrap();
                assert_eq!(
                    response_server_vm.call("main", Vec::new()).unwrap(),
                    BytecodeValue::Unit
                );
                let response_api = response_server_vm.latest_api().unwrap();
                assert_eq!(
                    response_server_vm
                        .invoke_api_route(
                            &response_api,
                            BytecodeRequestValue {
                                method: "GET".to_string(),
                                path: "/plain".to_string(),
                                ..BytecodeRequestValue::default()
                            },
                        )
                        .unwrap(),
                    BytecodeResponseValue {
                        status: 200,
                        content_type: "text/plain; charset=utf-8".to_string(),
                        body: "Objective Oxide".to_string(),
                        cookies: Vec::new(),
                    }
                );
                assert_eq!(
                    response_server_vm
                        .invoke_api_route(
                            &response_api,
                            BytecodeRequestValue {
                                method: "GET".to_string(),
                                path: "/asset".to_string(),
                                ..BytecodeRequestValue::default()
                            },
                        )
                        .unwrap(),
                    BytecodeResponseValue {
                        status: 200,
                        content_type: format!(
                            "{BYTECODE_FILE_CONTENT_TYPE_PREFIX}text/plain; charset=utf-8"
                        ),
                        body: "media/compiler-bootstrap-response.txt".to_string(),
                        cookies: Vec::new(),
                    }
                );
                assert_eq!(
                    response_server_vm
                        .invoke_api_route(
                            &response_api,
                            BytecodeRequestValue {
                                method: "GET".to_string(),
                                path: "/articles/objective%20oxide".to_string(),
                                ..BytecodeRequestValue::default()
                            },
                        )
                        .unwrap(),
                    BytecodeResponseValue {
                        status: 200,
                        content_type: "text/plain; charset=utf-8".to_string(),
                        body: "objective oxide".to_string(),
                        cookies: Vec::new(),
                    }
                );
                assert_eq!(
                    response_server_vm
                        .invoke_api_route(
                            &response_api,
                            BytecodeRequestValue {
                                method: "GET".to_string(),
                                path: "/articles/index".to_string(),
                                ..BytecodeRequestValue::default()
                            },
                        )
                        .unwrap(),
                    BytecodeResponseValue {
                        status: 200,
                        content_type: "text/plain; charset=utf-8".to_string(),
                        body: "index".to_string(),
                        cookies: Vec::new(),
                    }
                );
                assert_eq!(
                    response_server_vm
                        .invoke_api_route(
                            &response_api,
                            BytecodeRequestValue {
                                method: "PUT".to_string(),
                                path: "/record".to_string(),
                                body: "{\"title\":\"updated\"}".to_string(),
                                ..BytecodeRequestValue::default()
                            },
                        )
                        .unwrap(),
                    BytecodeResponseValue {
                        status: 200,
                        content_type: "application/json".to_string(),
                        body: "{\"title\":\"updated\"}".to_string(),
                        cookies: Vec::new(),
                    }
                );
                assert_eq!(
                    response_server_vm
                        .invoke_api_route(
                            &response_api,
                            BytecodeRequestValue {
                                method: "PATCH".to_string(),
                                path: "/record".to_string(),
                                body: "{\"complete\":true}".to_string(),
                                ..BytecodeRequestValue::default()
                            },
                        )
                        .unwrap(),
                    BytecodeResponseValue {
                        status: 200,
                        content_type: "application/json".to_string(),
                        body: "{\"complete\":true}".to_string(),
                        cookies: Vec::new(),
                    }
                );
                assert_eq!(
                    response_server_vm
                        .invoke_api_route(
                            &response_api,
                            BytecodeRequestValue {
                                method: "DELETE".to_string(),
                                path: "/record".to_string(),
                                ..BytecodeRequestValue::default()
                            },
                        )
                        .unwrap(),
                    BytecodeResponseValue {
                        status: 204,
                        content_type: "application/json".to_string(),
                        body: String::new(),
                        cookies: Vec::new(),
                    }
                );
                assert_eq!(
                    response_server_vm
                        .invoke_api_route(
                            &response_api,
                            BytecodeRequestValue {
                                method: "GET".to_string(),
                                path: "/search?q=oxide+language".to_string(),
                                ..BytecodeRequestValue::default()
                            },
                        )
                        .unwrap(),
                    BytecodeResponseValue {
                        status: 200,
                        content_type: "text/plain; charset=utf-8".to_string(),
                        body: "oxide language".to_string(),
                        cookies: Vec::new(),
                    }
                );
                assert_eq!(
                    response_server_vm
                        .invoke_api_route(
                            &response_api,
                            BytecodeRequestValue {
                                method: "POST".to_string(),
                                path: "/submit".to_string(),
                                body: "name=Objective+Oxide".to_string(),
                                ..BytecodeRequestValue::default()
                            },
                        )
                        .unwrap(),
                    BytecodeResponseValue {
                        status: 200,
                        content_type: "text/plain; charset=utf-8".to_string(),
                        body: "Objective Oxide".to_string(),
                        cookies: Vec::new(),
                    }
                );
                assert_eq!(
                    response_server_vm
                        .invoke_api_route(
                            &response_api,
                            BytecodeRequestValue {
                                method: "GET".to_string(),
                                path: "/current-session".to_string(),
                                headers: HashMap::from([(
                                    "cookie".to_string(),
                                    "theme=dark; session=signed-session-id".to_string(),
                                )]),
                                ..BytecodeRequestValue::default()
                            },
                        )
                        .unwrap(),
                    BytecodeResponseValue {
                        status: 200,
                        content_type: "text/plain; charset=utf-8".to_string(),
                        body: "signed-session-id".to_string(),
                        cookies: Vec::new(),
                    }
                );
                assert_eq!(
                    response_server_vm
                        .invoke_api_route(
                            &response_api,
                            BytecodeRequestValue {
                                method: "GET".to_string(),
                                path: "/session".to_string(),
                                ..BytecodeRequestValue::default()
                            },
                        )
                        .unwrap(),
                    BytecodeResponseValue {
                        status: 200,
                        content_type: "text/plain; charset=utf-8".to_string(),
                        body: "signed in".to_string(),
                        cookies: vec![
                            "session=signed-session-id; Path=/; HttpOnly; Secure; SameSite=Lax"
                                .to_string(),
                        ],
                    }
                );
                assert_eq!(
                    response_server_vm
                        .invoke_api_route(
                            &response_api,
                            BytecodeRequestValue {
                                method: "GET".to_string(),
                                path: "/moved".to_string(),
                                ..BytecodeRequestValue::default()
                            },
                        )
                        .unwrap(),
                    BytecodeResponseValue {
                        status: 303,
                        content_type: BYTECODE_REDIRECT_CONTENT_TYPE.to_string(),
                        body: "/page".to_string(),
                        cookies: Vec::new(),
                    }
                );
                assert_eq!(
                    response_server_vm
                        .invoke_api_route(
                            &response_api,
                            BytecodeRequestValue {
                                method: "GET".to_string(),
                                path: "/page".to_string(),
                                ..BytecodeRequestValue::default()
                            },
                        )
                        .unwrap(),
                    BytecodeResponseValue {
                        status: 200,
                        content_type: "text/html; charset=utf-8".to_string(),
                        body: "<h1>Objective Oxide</h1>".to_string(),
                        cookies: Vec::new(),
                    }
                );

                let mut tools_settings = HashMap::new();
                tools_settings.insert(
                    "compiler.input".to_string(),
                    tools_example_path.to_string_lossy().to_string(),
                );
                tools_settings.insert("compiler.mode".to_string(), "bytecode-value".to_string());
                let mut tools_compiler_vm =
                    BytecodeVm::parse(&compiler_bytecode, tools_settings).unwrap();
                tools_compiler_vm.max_call_depth = 256;
                let tools_program_bytecode =
                    match tools_compiler_vm.call("main", Vec::new()).unwrap() {
                        BytecodeValue::String(bytecode) => bytecode,
                        value => panic!(
                            "compiler artifact returned {} instead of bytecode",
                            format_bytecode_value(&value)
                        ),
                    };

                assert_eq!(
                    execute_bytecode_for_host(&tools_program_bytecode).unwrap(),
                    vec![
                        "uppercase",
                        "OBJECTIVE OXIDE",
                        "uppercase",
                        "OBJECTIVE OXIDE"
                    ]
                );
            })
            .unwrap()
            .join()
            .unwrap();
    }

    #[test]
    fn bytecode_vm_validates_versioned_module_headers() {
        let bytecode = "oox-bytecode 1\nmodule examples/main.oox\nimport stdlib/core.oox\ncapability filesystem\ncapability models\nconstant string \"compiled\"\nentry main\nfn main\nload_const 0\nreturn_value\nend";

        let mut vm = BytecodeVm::parse(bytecode, HashMap::new()).unwrap();
        assert_eq!(
            vm.call("main", Vec::new()).unwrap(),
            BytecodeValue::String("compiled".to_string())
        );
        assert!(
            execute_bytecode_for_host("oox-bytecode 2\nentry main\nfn main\nend")
                .unwrap_err()
                .starts_with("unsupported bytecode module format")
        );
        assert_eq!(
            execute_bytecode_for_host("oox-bytecode 1\nentry main\nfn main\nend").unwrap_err(),
            "bytecode module header is missing module identity"
        );
        assert_eq!(
            execute_bytecode_for_host(
                "oox-bytecode 1\nmodule examples/main.oox\nimport stdlib/core.oox\nimport stdlib/core.oox\nentry main\nfn main\nend"
            )
            .unwrap_err(),
            "bytecode module import metadata is invalid"
        );
        assert_eq!(
            execute_bytecode_for_host(
                "oox-bytecode 1\nmodule examples/main.oox\ncapability models\ncapability filesystem\nentry main\nfn main\nend"
            )
            .unwrap_err(),
            "bytecode capability metadata is invalid"
        );
        let error = execute_bytecode_for_host_with_settings(
            bytecode,
            HashMap::from([(
                "runtime.allowed_capabilities".to_string(),
                "filesystem".to_string(),
            )]),
        )
        .unwrap_err();
        assert_eq!(error, "bytecode requires denied capabilities: models");
        assert_eq!(
            execute_bytecode_for_host_with_settings(
                bytecode,
                HashMap::from([(
                    "runtime.allowed_capabilities".to_string(),
                    "filesystem,models".to_string(),
                )]),
            )
            .unwrap(),
            Vec::<String>::new()
        );
        assert_eq!(
            execute_bytecode_for_host(
                "oox-bytecode 1\nmodule examples/main.oox\nconstant decimal 1\nentry main\nfn main\nend"
            )
            .unwrap_err(),
            "bytecode constant metadata is invalid"
        );
        let mut scalar_constants = BytecodeVm::parse(
            "oox-bytecode 1\nmodule examples/main.oox\nconstant number 7\nconstant bool true\nentry main\nfn main\nload_const 0\nreturn_value\nend",
            HashMap::new(),
        )
        .unwrap();
        assert_eq!(
            scalar_constants.call("main", Vec::new()).unwrap(),
            BytecodeValue::Number(7)
        );
        assert_eq!(
            execute_bytecode_for_host(
                "oox-bytecode 1\nmodule examples/main.oox\nentry main\nfn main\nload_const 0\nend"
            )
            .unwrap_err(),
            "unknown bytecode constant `0`"
        );
        assert_eq!(
            execute_bytecode_for_host_with_settings(
                "oox-bytecode 1\nmodule examples/main.oox\ndebug main examples/main.oox 7\nentry main\nfn main\nload_const 0\nend",
                HashMap::from([(
                    "runtime.debug_locations".to_string(),
                    "true".to_string(),
                )]),
            )
            .unwrap_err(),
            "unknown bytecode constant `0` at examples/main.oox:7"
        );
        assert_eq!(
            execute_bytecode_for_host(
                "oox-bytecode 1\nmodule examples/main.oox\ndebug main examples/main.oox 0\nentry main\nfn main\nend"
            )
            .unwrap_err(),
            "bytecode debug metadata is invalid"
        );
    }

    #[test]
    fn oox_scalar_runtime_executes_compiler_output_and_rejects_unsupported_code() {
        thread::Builder::new()
            .stack_size(64 * 1024 * 1024)
            .spawn(|| {
                let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
                let compiler_source = include_str!("../../../compiler/ooxc.oox");
                let compiler_program = Parser::new(compiler_source)
                    .unwrap()
                    .parse_program()
                    .unwrap();
                let mut seed = Runtime::with_options(
                    &compiler_program,
                    RuntimeOptions {
                        settings: HashMap::from([
                            ("compiler.mode".into(), "bytecode-value".into()),
                            ("compiler.input".into(), root.join("compiler/ooxc.oox").to_string_lossy().into_owned()),
                        ]),
                        ..RuntimeOptions::default()
                    }.for_compiler_invocation(),
                );
                let compiler_artifact = match seed.run_main().unwrap() {
                    Value::String(value) => value,
                    value => panic!("compiler seed returned {value:?}"),
                };
                let mut boundary_vm = BytecodeVm::parse(&compiler_artifact, HashMap::new()).unwrap();
                let lookup_receiver = boundary_vm.construct_bytecode_object("OxCompiler", vec![BytecodeValue::String("oox-ir".into())]).unwrap();
                let long_records = format!("{}last", "other\n".repeat(4096));
                for (name, records, expected) in [
                    ("last", long_records.as_str(), true),
                    ("missing", long_records.as_str(), false),
                    ("other", long_records.as_str(), true),
                    ("", "", false),
                    ("", "\n", true),
                    ("beta", "alpha\r\nbeta\r\n", true),
                    ("bet", "alpha\nbeta\n", false),
                    ("tail", "head\ntail", true),
                    ("again", "again\nagain\n", true),
                    ("last", long_records.as_str(), true),
                ] {
                    assert_eq!(boundary_vm.send_bytecode_message(lookup_receiver.clone(), "hasDeclaredName:records:", vec![BytecodeValue::String(name.into()), BytecodeValue::String(records.into())]).unwrap(), BytecodeValue::Bool(expected));
                }
                let import_receiver = boundary_vm.construct_bytecode_object("OxCompiler", vec![BytecodeValue::String("oox-ir".into())]).unwrap();
                let import_path = root.join("fixtures/compiler-bootstrap-import-function-main.oox").to_string_lossy().into_owned();
                let duplicate_path = root.join("media/compiler-bootstrap-import-budget-duplicate.oox").to_string_lossy().into_owned();
                for (path, depth, sources, diagnostic) in [
                    (import_path.as_str(), 2, 2, ""),
                    (import_path.as_str(), 1, 2, "bootstrap bytecode import depth limit exceeded"),
                    (import_path.as_str(), 2, 1, "bootstrap bytecode import source limit exceeded"),
                    (import_path.as_str(), 0, 2, "bootstrap bytecode import depth limit must be positive"),
                    (import_path.as_str(), 2, 0, "bootstrap bytecode import source limit must be positive"),
                    (duplicate_path.as_str(), 2, 2, ""),
                    (import_path.as_str(), 2, 2, ""),
                ] {
                    let tokens = boundary_vm.send_bytecode_message(import_receiver.clone(), "bytecodeLexWithImports:depthLimit:sourceLimit:", vec![BytecodeValue::String(path.into()), BytecodeValue::Number(depth), BytecodeValue::Number(sources)]).unwrap();
                    assert!(matches!(tokens, BytecodeValue::String(value) if value.is_empty() == !diagnostic.is_empty()));
                    assert_eq!(boundary_vm.send_bytecode_message(import_receiver.clone(), "bytecodeImportDiagnostic", vec![]).unwrap(), BytecodeValue::String(diagnostic.into()));
                }
                let default_tokens = boundary_vm.send_bytecode_message(import_receiver.clone(), "bytecodeLexWithImports:", vec![BytecodeValue::String(import_path)]).unwrap();
                assert!(matches!(default_tokens, BytecodeValue::String(value) if !value.is_empty()));
                assert_eq!(boundary_vm.send_bytecode_message(import_receiver, "bytecodeImportDiagnostic", vec![]).unwrap(), BytecodeValue::String("".into()));
                let boundary_receiver = boundary_vm.construct_bytecode_object("OxCompiler", vec![BytecodeValue::String("oox-ir".into())]).unwrap();
                let nested_argument = format!("{}ident object\nident read\n{}comma\nstring suffix\nrparen", "lbracket\n".repeat(300), "rbracket\n".repeat(300));
                let static_argument = "ident String\ndot\nident concat\nlparen\nstring left\ncomma\nstring right\nrparen\ncomma\nnumber 7\nrparen";
                for (tokens, suffix) in [
                    (nested_argument.as_str(), "string suffix\nrparen"),
                    (static_argument, "number 7\nrparen"),
                    ("number 1\ncomma\nnumber 2\nrparen", "number 2\nrparen"),
                    ("ident f\nlparen\nnumber 1\ncomma\nnumber 2\nrparen\nrparen", ""),
                    ("", ""),
                    ("lbracket\nident self\nident next\ncomma\nnumber 1", ""),
                ] {
                    assert_eq!(boundary_vm.send_bytecode_message(boundary_receiver.clone(), "bytecodeAfterFirstArgument:", vec![BytecodeValue::String(tokens.into())]).unwrap(), BytecodeValue::String(suffix.into()));
                }
                for tokens in [nested_argument.as_str(), static_argument] {
                    assert_eq!(boundary_vm.send_bytecode_message(boundary_receiver.clone(), "bytecodeCallArity:count:", vec![BytecodeValue::String(tokens.into()), BytecodeValue::String("0".into())]).unwrap(), BytecodeValue::String("2".into()));
                }
                let field_chain = format!("ident holder\n{}comma\nnumber 2\nrparen", "dot\nident field\n".repeat(300));
                assert_eq!(boundary_vm.send_bytecode_message(boundary_receiver.clone(), "bytecodeCallArity:count:", vec![BytecodeValue::String(field_chain), BytecodeValue::String("0".into())]).unwrap(), BytecodeValue::String("2".into()));
                let call_suffix = boundary_vm.send_bytecode_message(boundary_receiver.clone(), "bytecodeAfterCall:", vec![BytecodeValue::String("lparen\nlparen\nrparen\nrparen\nident tail".into())]).unwrap();
                assert_eq!(call_suffix, BytecodeValue::String("ident tail".into()));
                assert_eq!(boundary_vm.send_bytecode_message(boundary_receiver.clone(), "bytecodeAfterCall:", vec![BytecodeValue::String("lparen\nnumber 1".into())]).unwrap(), BytecodeValue::String("".into()));
                assert_eq!(boundary_vm.send_bytecode_message(boundary_receiver.clone(), "bytecodeMessageDiagnostic", vec![]).unwrap(), BytecodeValue::String("unterminated bytecode call".into()));
                assert_eq!(boundary_vm.send_bytecode_message(boundary_receiver.clone(), "bytecodeAfterCall:", vec![BytecodeValue::String("".into())]).unwrap(), BytecodeValue::String("".into()));
                assert_eq!(boundary_vm.send_bytecode_message(boundary_receiver.clone(), "bytecodeMessageDiagnostic", vec![]).unwrap(), BytecodeValue::String("unterminated bytecode call".into()));
                let message_receiver = boundary_vm.construct_bytecode_object("OxCompiler", vec![BytecodeValue::String("oox-ir".into())]).unwrap();
                assert_eq!(boundary_vm.send_bytecode_message(message_receiver.clone(), "bytecodeAfterMessageExpression:", vec![BytecodeValue::String("ident self\nlbracket\nident self\nrbracket\nrbracket\nident after".into())]).unwrap(), BytecodeValue::String("ident after".into()));
                assert_eq!(boundary_vm.send_bytecode_message(message_receiver.clone(), "bytecodeAfterMessageExpression:", vec![BytecodeValue::String("ident self".into())]).unwrap(), BytecodeValue::String("".into()));
                assert_eq!(boundary_vm.send_bytecode_message(message_receiver, "bytecodeMessageDiagnostic", vec![]).unwrap(), BytecodeValue::String("unterminated bytecode message".into()));
                let deep_tokens = format!("{}{}ident final", "lparen\n".repeat(300), "rparen\n".repeat(300));
                assert_eq!(boundary_vm.send_bytecode_message(boundary_receiver.clone(), "bytecodeAfterCall:", vec![BytecodeValue::String(deep_tokens)]).unwrap(), BytecodeValue::String("ident final".into()));
                let recovered = boundary_vm.send_bytecode_message(boundary_receiver.clone(), "bytecode:", vec![BytecodeValue::String("fn\nident main\nlparen\nrparen\nlbrace\nrbrace".into())]).unwrap();
                assert!(matches!(recovered, BytecodeValue::String(value) if value.starts_with("entry main\nfn main")));
                assert_eq!(boundary_vm.send_bytecode_message(boundary_receiver, "bytecodeMessageDiagnostic", vec![]).unwrap(), BytecodeValue::String("".into()));
                let compile = |path: &str| {
                    let mut compiler = BytecodeVm::parse(
                        &compiler_artifact,
                        HashMap::from([
                                ("compiler.mode".into(), "bytecode-value".into()),
                                ("runtime.max_execution_ms".into(), "120000".into()),
                                (
                                    "compiler.input".into(),
                                    root.join(path).to_string_lossy().into_owned(),
                                ),
                            ]),
                    ).unwrap();
                    compiler.max_call_depth = 256;
                    match compiler.call("main", Vec::new()).unwrap() {
                        BytecodeValue::String(value) => {
                            assert!(!value.contains("compiler-error\n"), "{value}");
                            value
                        }
                        value => panic!("compiler returned {value:?}"),
                    }
                };
                let runtime_bytecode = compile("runtime/scalar-vm.oox");
                assert_eq!(execute_bytecode_for_host(&compile("runtime/stack-budget-driver.oox")).unwrap(), stack_budget_expected());
                assert_eq!(execute_bytecode_for_host(&compile("runtime/local-budget-driver.oox")).unwrap(), local_budget_expected());
                assert!(runtime_bytecode.contains("\nfn main\n"), "{runtime_bytecode}");
                let child_bytecode = compile("fixtures/runtime-scalar-program.oox");
                let function_bytecode = compile("fixtures/runtime-scalar-functions.oox");
                let object_bytecode = compile("fixtures/runtime-object-program.oox");
                let state_bytecode = compile("fixtures/runtime-object-state-program.oox");
                let state_reference = execute_bytecode_for_host(&state_bytecode).unwrap();
                assert_eq!(state_reference, object_state_expected());
                let state_expected = format!("{}\n", state_reference.join("\n"));
                let rebinding_bytecode = compile("fixtures/runtime-self-rebinding-program.oox");
                let rebinding_program = Parser::new(include_str!("../../../fixtures/runtime-self-rebinding-program.oox")).unwrap().parse_program().unwrap();
                let mut rebinding_source = Runtime::new(&rebinding_program);
                rebinding_source.run_main().unwrap();
                assert_eq!(rebinding_source.output, vec!["3", "10", "11", "3", "11", "12", "3", "12", "21", "3", "31", "3"]);
                assert_eq!(execute_bytecode_for_host(&compiler_bytecode_summary(&rebinding_program)).unwrap(), rebinding_source.output);
                let rebinding_reference = execute_bytecode_for_host(&rebinding_bytecode).unwrap();
                assert_eq!(rebinding_reference, rebinding_source.output);
                let rebinding_expected = format!("{}\n", rebinding_reference.join("\n"));
                let member_bytecode = compile("fixtures/runtime-member-read-program.oox");
                assert_eq!(execute_bytecode_for_host(&member_bytecode).unwrap(), member_read_expected());
                let member_expected = format!("{}\n", member_read_expected().join("\n"));
                let chain_program = Parser::new(include_str!("../../../fixtures/runtime-call-field-chain-program.oox")).unwrap().parse_program().unwrap();
                typecheck_program(&chain_program).unwrap();
                let mut chain_source = Runtime::new(&chain_program);
                chain_source.run_main().unwrap();
                assert_eq!(chain_source.output, vec!["7", "9", "9", "chain argument", "chain suffix"]);
                assert_eq!(execute_bytecode_for_host(&compiler_bytecode_summary(&chain_program)).unwrap(), chain_source.output);
                let chain_bytecode = compile("fixtures/runtime-call-field-chain-program.oox");
                assert_eq!(execute_bytecode_for_host(&chain_bytecode).unwrap(), chain_source.output);
                let chain_expected = format!("{}\n", chain_source.output.join("\n"));
                let syntax_bytecode = compile("runtime/json-syntax-parser-driver.oox");
                let syntax_output = run_json_syntax_parser_driver(include_str!("../../../runtime/json-syntax-parser-driver.oox"));
                assert_eq!(execute_bytecode_for_host(&syntax_bytecode).unwrap(), syntax_output);
                let syntax_expected = format!("{}\n", syntax_output.join("\n"));
                for write_path in ["fixtures/compiler-nonself-field-write.oox", "fixtures/compiler-chained-field-write.oox"] {
                    let write_program = Parser::new(&fs::read_to_string(root.join(write_path)).unwrap()).unwrap().parse_program().unwrap();
                    let mut write_source = Runtime::new(&write_program);
                    write_source.run_main().unwrap();
                    assert_eq!(write_source.output, vec!["7"]);
                    assert_eq!(execute_bytecode_for_host(&compile(write_path)).unwrap(), write_source.output);
                }
                let write_bytecode = compile("fixtures/runtime-member-write-program.oox");
                assert_eq!(execute_bytecode_for_host(&write_bytecode).unwrap(), member_write_expected());
                let write_expected = format!("{}\n", member_write_expected().join("\n"));
                let bare_bytecode = compile("fixtures/runtime-bare-constructor-program.oox");
                assert_eq!(execute_bytecode_for_host(&bare_bytecode).unwrap(), vec!["11", "11", "3", "7", "3"]);
                let bare_expected = "11\n11\n3\n7\n3\n".to_owned();
                let selector_bytecode = compile("fixtures/runtime-selector-boundary-program.oox");
                assert_eq!(execute_bytecode_for_host(&selector_bytecode).unwrap(), vec!["7", "8", "10", "9", "one", "two"]);
                let selector_expected = "7\n8\n10\n9\none\ntwo\n".to_owned();
                let buffer_bytecode = compile("fixtures/runtime-buffer-program.oox");
                let cursor_bytecode = compile("fixtures/runtime-cursor-program.oox");
                let string_bytecode = compile("fixtures/runtime-string-program.oox");
                let string_reference = execute_bytecode_for_host(&string_bytecode).unwrap();
                assert_eq!(string_reference, vec!["\u{e9}", "\u{1f600}tail", "one", "two\r\n", "one\r", "", "true", "false", "true", "false", "true", "true", "false", "true", "false", "true", "false", "true", "false", "false", "42", "-9223372036854775808", "9223372036854775807", "0"]);
                let string_expected = format!("{}\n", string_reference.join("\n"));
                let json_array_bytecode = compile("fixtures/runtime-json-array-program.oox");
                let json_array_reference = execute_bytecode_for_host(&json_array_bytecode).unwrap();
                assert_eq!(json_array_reference[0], "[]");
                let original: serde_json::Value = serde_json::from_str(&json_array_reference[1]).unwrap();
                assert_eq!(original, serde_json::json!(["", "line one\nline two", "quoted \"text\" and \\slash", "\u{e9}\u{1f600}\0", i64::MIN, i64::MAX]));
                assert_eq!(json_array_reference[2], json_array_reference[3]);
                assert_eq!(json_array_reference[4], json_array_reference[5]);
                let modified: serde_json::Value = serde_json::from_str(&json_array_reference[4]).unwrap();
                assert_eq!(modified.as_array().unwrap().last().unwrap(), "function");
                assert_eq!(serde_json::from_str::<serde_json::Value>(&json_array_reference[6]).unwrap(), serde_json::json!([modified]));
                assert_eq!(json_array_reference[7], json_array_reference[8]);
                let json_array_expected = format!("{}\n", json_array_reference.join("\n"));
                let json_object_bytecode = compile("fixtures/runtime-json-object-program.oox");
                let object_program = Parser::new(include_str!("../../../fixtures/runtime-json-object-program.oox")).unwrap().parse_program().unwrap();
                let mut object_source = Runtime::new(&object_program);
                object_source.run_main().unwrap();
                let json_object_reference = execute_bytecode_for_host(&json_object_bytecode).unwrap();
                assert_eq!(object_source.output, json_object_reference);
                assert_eq!(json_object_reference[0], "{}");
                assert_eq!(json_object_reference[2], "function");
                assert_eq!(json_object_reference[3], i64::MIN.to_string());
                assert_eq!(json_object_reference[4], "true");
                assert_eq!(json_object_reference[6], "detached");
                assert_eq!(json_object_reference[11], r#"{"name":"field"}"#);
                assert_eq!(json_object_reference[12], "replaced");
                let json_object_expected = format!("{}\n", json_object_reference.join("\n"));
                let json_alias_bytecode = compile("fixtures/runtime-json-alias-program.oox");
                let alias_program = Parser::new(include_str!("../../../fixtures/runtime-json-alias-program.oox")).unwrap().parse_program().unwrap();
                let mut alias_source = Runtime::new(&alias_program);
                alias_source.run_main().unwrap();
                let alias_reference = execute_bytecode_for_host(&json_alias_bytecode).unwrap();
                assert_eq!(alias_source.output, alias_reference);
                let alias_expected = format!("{}\n", alias_reference.join("\n"));
                let cursor_reference = execute_bytecode_for_host(&cursor_bytecode).unwrap();
                let cursor_expected = format!("{}\n", cursor_reference.join("\n"));
                assert_eq!(cursor_reference, vec!["<SourceCursor 0>", "A", "A", "A", "\n", "<SourceCursor 2>", "B", "true", "\0", "\0", "<SourceCursor 3>", "<TokenCursor 0>", "one", "", "one", "one", "", "two", "two", "", "two", "true", "", "", "<TokenCursor 3>", "lparen\nlparen\nrparen\nrparen", "ident call", "ident call", "lparen\nlparen\nrparen\nrparen", "lparen", "lparen\nlparen\nrparen\nrparen\ntail", "lparen\nident value", "", "<Object #1>"]);
                let buffer_reference = execute_bytecode_for_host(&buffer_bytecode).unwrap();
                let buffer_expected = format!("{}\n", buffer_reference.join("\n"));
                assert_eq!(buffer_reference, vec!["true", "3", "<TokenBuffer 3>", "", "line one\nline two", "quoted \"text\" and \\slash", "tail", "true", "", "false", "last", "5", "\nline one\nline two\nquoted \"text\" and \\slash\ntail\nlast", "line one\nline twoquoted \"text\" and \\slashtaillast", "", "0", "<Object #1>"]);
                let mut object_reference = BytecodeVm::parse(&object_bytecode, HashMap::new()).unwrap();
                assert_eq!(object_reference.call("main", Vec::new()).unwrap(), BytecodeValue::Number(42));
                assert_eq!(object_reference.output, vec!["<Object #1>", "7", "42", "42", "11", "9", "42", "3"]);
                let mut function_reference = BytecodeVm::parse(&function_bytecode, HashMap::new()).unwrap();
                assert_eq!(function_reference.call("main", Vec::new()).unwrap(), BytecodeValue::Number(42));
                assert_eq!(function_reference.output, vec!["19", "10", "10", "7", "100"]);
                let reference = execute_bytecode_for_host(&child_bytecode).unwrap();
                let expected = format!("{}\n", reference.join("\n"));
                assert_eq!(expected, "42\nObjective Oxide\ntrue\nline one\nline two\nquoted \"text\" and \\slash\nfalse\n9223372036854775807\n3\n2\n1\nmatched\ndifferent\n");
                let mut runtime_program = Parser::new(include_str!("../../../runtime/scalar-vm.oox"))
                    .unwrap()
                    .parse_program()
                    .unwrap();
                let mut codec_program = Parser::new(include_str!("../../../runtime/json-string-codec.oox")).unwrap().parse_program().unwrap();
                codec_program.items.retain(|item| !matches!(item, Item::Function(function) if function.name == "main"));
                runtime_program.items.extend(codec_program.items);
                let path = env::temp_dir().join(format!(
                    "objective-oxide-scalar-vm-{}-{}.ooxbc",
                    std::process::id(),
                    now_epoch_ms()
                ));
                let base = "oox-bytecode 1\nmodule test.oox\nentry main\nfn main\n";
                let cases = [
                    (write_bytecode, "10000", write_expected),
                    (bare_bytecode, "10000", bare_expected),
                    (selector_bytecode, "10000", selector_expected),
                    (member_bytecode, "10000", member_expected),
                    (chain_bytecode, "10000", chain_expected),
                    (syntax_bytecode, "100000", syntax_expected),
                    (rebinding_bytecode, "10000", rebinding_expected),
                    (state_bytecode, "10000", state_expected),
                    (json_object_bytecode, "10000", json_object_expected),
                    (json_alias_bytecode, "10000", alias_expected),
                    (json_array_bytecode, "10000", json_array_expected),
                    (string_bytecode, "10000", string_expected),
                    (cursor_bytecode, "10000", cursor_expected),
                    (buffer_bytecode, "10000", buffer_expected),
                    (child_bytecode.clone(), "10000", expected),
                    (
                        child_bytecode,
                        "1",
                        "runtime-error\nscalar instruction budget exceeded".into(),
                    ),
                    (
                        format!("{base}pop\nend"),
                        "10000",
                        "runtime-error\nscalar stack underflow".into(),
                    ),
                    (
                        format!("{base}load_const 9\nend"),
                        "10000",
                        "runtime-error\nunknown scalar constant".into(),
                    ),
                    (
                        format!("{base}jump nowhere\nend"),
                        "10000",
                        "runtime-error\nunknown scalar label: nowhere".into(),
                    ),
                    (
                        format!("{base}call File.read 1\nend"),
                        "10000",
                        "runtime-error\nunsupported scalar call: File.read 1".into(),
                    ),
                    (
                        format!("{base}end\ntrailer"),
                        "10000",
                        "runtime-error\nunexpected scalar module trailer".into(),
                    ),
                    (
                        format!("{base}end"),
                        "0",
                        "runtime-error\nscalar instruction limit must be positive".into(),
                    ),
                ];
                let additional_cases = [
                    ("oox-bytecode 1\nmodule test.oox\nimport library.oox\nentry main\nfn main\nend".into(), "10000", "".into()),
                    ("oox-bytecode 1\nmodule test.oox\nimport \nentry main\nfn main\nend".into(), "10000", "runtime-error\ninvalid scalar import metadata".into()),
                    ("oox-bytecode 1\nmodule test.oox\nimport x\nimport x\nentry main\nfn main\nend".into(), "10000", "runtime-error\nduplicate scalar import metadata".into()),
                    ("oox-bytecode 1\nmodule test.oox\nconstant number 0\nimport x\nentry main\nfn main\nend".into(), "10000", "runtime-error\nmisplaced scalar import metadata".into()),
                    (format!("{base}load_const -1\nend"), "10000", "runtime-error\nunknown scalar constant".into()),
                    (format!("{base}load_local missing\nend"), "10000", "runtime-error\nunknown scalar local".into()),
                    (format!("{base}push_bool true\npush_number 1\ncall Number.add 2\nend"), "10000", "runtime-error\nscalar Number.add expected Number arguments".into()),
                    ("oox-bytecode 2\nmodule test.oox".into(), "10000", "runtime-error\nunsupported scalar module format".into()),
                    ("oox-bytecode 1\nmodule \nentry main\nfn main\nend".into(), "10000", "runtime-error\nmissing scalar module identity".into()),
                    ("oox-bytecode 1\nmodule test.oox\ncapability filesystem\nentry main\nfn main\nend".into(), "10000", "runtime-error\nunsupported scalar metadata: capability filesystem".into()),
                    (format!("{base}label spin\njump spin\nend"), "7", "runtime-error\nscalar instruction budget exceeded".into()),
                    (format!("{base}label same\nlabel same\nend"), "10000", "runtime-error\nduplicate scalar label: same".into()),
                    (format!("{base}label \nend"), "10000", "runtime-error\nempty scalar label".into()),
                    (format!("{base}push_number 1\njump_if_false target\nlabel target\nend"), "10000", "runtime-error\nscalar jump_if_false expected Bool".into()),
                    (format!("{base}push_bool true\njump_if_false absent\nend"), "10000", "runtime-error\nunknown scalar label: absent".into()),
                    (format!("{base}construct Widget 0\nend"), "10000", "runtime-error\nunknown scalar class: Widget".into()),
                    (object_bytecode.clone(), "10000", "<Object #1>\n7\n42\n42\n11\n9\n42\n3\n".into()),
                    (object_bytecode, "8", "runtime-error\nscalar instruction budget exceeded".into()),
                    (format!("{base}push_number 1\nload_field value\nend"), "10000", "runtime-error\nscalar operation expected object".into()),
                    (format!("{base}construct Empty 0\nload_field missing\nend\nclass Empty\nend_class"), "10000", "runtime-error\nunknown scalar field".into()),
                    (format!("{base}construct Empty 0\nsend absent 0\nend\nclass Empty\nend_class"), "10000", "runtime-error\nunknown scalar selector: absent".into()),
                    (format!("{base}construct Empty 1\nend\nclass Empty\nend_class"), "10000", "runtime-error\nscalar class has no initializer for arguments".into()),
                    (format!("{base}construct Empty 0\nend\nclass Empty\nend_class\nclass Empty\nend_class"), "10000", "runtime-error\nduplicate scalar class".into()),
                    (format!("{base}end\nclass Empty\nfield x\nfield x\nend_class"), "10000", "runtime-error\nduplicate scalar field".into()),
                    (format!("{base}end\nclass Empty\nmsg value\nreturn_unit\nend_msg\nmsg value\nend_msg\nend_class"), "10000", "runtime-error\nduplicate scalar function: Empty::msg::value".into()),
                    (format!("{base}end\nclass Empty\nfield x"), "10000", "runtime-error\nunterminated scalar class".into()),
                    (format!("{base}end\nclass Empty\nmsg value\nend_class"), "10000", "runtime-error\nunterminated scalar function".into()),
                    (format!("{base}construct Empty 0\nsend value nope\nend\nclass Empty\nend_class"), "10000", "runtime-error\ninvalid scalar message arity".into()),
                    (format!("{base}push_number 8\nconstruct Empty 0\nstore_field missing\nend\nclass Empty\nend_class"), "10000", "runtime-error\nunknown scalar field".into()),
                    (format!("{base}construct Empty 0\nsend value 0\nend\nclass Empty\nmsg value\nparam x\nreturn_unit\nend_msg\nend_class"), "10000", "runtime-error\nscalar function arity mismatch".into()),
                    (format!("{base}construct Empty 0\nend\nclass Empty\ninit\nparam x\nend_init\nend_class"), "10000", "runtime-error\nscalar function arity mismatch".into()),
                    (format!("{base}construct Empty 0\nsend value 0\nend\nclass Empty\nmsg value\nload_local self\nsend value 0\nreturn_value\nend_msg\nend_class"), "10000", "runtime-error\nscalar call depth exceeded".into()),
                    (function_bytecode.clone(), "10000", "19\n10\n10\n7\n100\n".into()),
                    (function_bytecode, "8", "runtime-error\nscalar instruction budget exceeded".into()),
                    (format!("{base}call main 0\nend"), "10000", "runtime-error\nscalar call depth exceeded".into()),
                    (format!("{base}call helper 0\nend\nfn helper\nparam x\nreturn_unit\nend"), "10000", "runtime-error\nscalar function arity mismatch".into()),
                    (format!("{base}call helper 1\nend\nfn helper\nparam x\nreturn_unit\nend"), "10000", "runtime-error\nscalar stack underflow".into()),
                    (format!("{base}end\nfn main\nend"), "10000", "runtime-error\nduplicate scalar function: main".into()),
                    (format!("{base}param x\nparam x\nend"), "10000", "runtime-error\nduplicate scalar parameter".into()),
                    (format!("{base}push_bool true\nparam x\nend"), "10000", "runtime-error\nscalar parameter after instruction".into()),
                    (format!("{base}param \nend"), "10000", "runtime-error\nempty scalar parameter".into()),
                    ("oox-bytecode 1\nmodule test.oox\nentry main\nfn other\nend".into(), "10000", "runtime-error\nmissing scalar main function".into()),
                    (format!("{base}param x\nend"), "10000", "runtime-error\nscalar function arity mismatch".into()),
                    (format!("{base}call helper 0\nend\nfn helper\nend"), "1", "".into()),
                    (format!("{base}jump secret\nend\nfn helper\nlabel secret\nend"), "10000", "runtime-error\nunknown scalar label: secret".into()),
                    (format!("{base}label shared\ncall helper 0\npush_number 2\ncall Number.add 2\ncall println 1\npop\nend\nfn helper\nlabel shared\npush_number 9\nreturn_value\nend"), "10000", "11\n".into()),
                    (base.into(), "10000", "runtime-error\nunterminated scalar function".into()),
                ];
                let resource_cases = [
                    (format!("{base}construct Empty 0\npop\nconstruct Empty 0\nend\nclass Empty\nend_class"), "10000", "1", "65536", "runtime-error\nscalar object allocation budget exceeded".into()),
                    (format!("{base}label allocate\nconstruct Empty 0\npop\njump allocate\nend\nclass Empty\nend_class"), "10000", "2", "65536", "runtime-error\nscalar object allocation budget exceeded".into()),
                    (format!("{base}construct Empty 0\npop\nend\nclass Empty\nend_class"), "10000", "1", "65536", "".into()),
                    (format!("{base}construct Empty 0\nstore_local object\npush_number 1\nload_local object\nstore_field value\npush_number 2\nload_local object\nstore_field value\nend\nclass Empty\nfield value\nend_class"), "10000", "1", "65536", "".into()),
                    (format!("{base}end"), "10000", "0", "65536", "runtime-error\nscalar object limit must be positive".into()),
                    (format!("{base}end"), "10000", "-1", "65536", "runtime-error\nscalar object limit must be positive".into()),
                    (format!("{base}end"), "10000", "1", "0", "runtime-error\nscalar output character limit must be positive".into()),
                    (format!("{base}end"), "10000", "1", "-1", "runtime-error\nscalar output character limit must be positive".into()),
                    (format!("{base}push_string \"ab\"\ncall println 1\npop\nend"), "10000", "1", "3", "ab\n".into()),
                    (format!("{base}push_string \"ab\"\ncall println 1\npop\nend"), "10000", "1", "2", "runtime-error\nscalar output character budget exceeded".into()),
                    (format!("{base}push_string \"\"\ncall println 1\npop\nend"), "10000", "1", "1", "\n".into()),
                    (format!("{base}push_string \"\\u00e9\\ud83d\\ude00\"\ncall println 1\npop\nend"), "10000", "1", "3", "\u{e9}\u{1f600}\n".into()),
                    (format!("{base}push_string \"x\"\ncall println 1\npop\ncall helper 0\nend\nfn helper\npush_string \"x\"\ncall println 1\npop\nend"), "10000", "1", "3", "runtime-error\nscalar output character budget exceeded".into()),
                ];
                let mut string_cases = Vec::new();
                for target in ["String.firstChar", "String.afterFirstChar", "String.firstLine", "String.afterFirstLine", "String.isEmpty", "String.isDigit", "String.isIdentifierStart", "String.isIdentifierContinue", "String.isWhitespace"] {
                    for input in ["", "a", "\u{e9}\u{1f600}", "\0x", "\n", "\r\n", "a\r", "a\r\nb\r\n", "a\n\nb", "\r\r\nlast", "quoted \"text\"\\tail"] {
                        let module = format!("{base}push_string {}\ncall {target} 1\ncall println 1\npop\nend", serde_json::to_string(input).unwrap());
                        let expected = format!("{}\n", execute_bytecode_for_host(&module).unwrap().join("\n"));
                        string_cases.push((module, "10000", expected));
                    }
                    string_cases.push((format!("{base}push_bool true\ncall {target} 1\nend"), "10000", format!("runtime-error\nscalar {target} expected String argument")));
                    string_cases.push((format!("{base}call {target} 1\nend"), "10000", "runtime-error\nscalar stack underflow".into()));
                    string_cases.push((format!("{base}call {target} 0\nend"), "10000", format!("runtime-error\nunsupported scalar call: {target} 0")));
                }
                for (input, prefix) in [("", ""), ("abc", ""), ("", "a"), ("abc", "ab"), ("abc", "abcd"), ("abc", "ac"), ("\u{e9}\u{1f600}", "\u{e9}"), ("\0x", "\0"), ("a", "a\0")] {
                    let module = format!("{base}push_string {}\npush_string {}\ncall String.startsWith 2\ncall println 1\npop\nend", serde_json::to_string(input).unwrap(), serde_json::to_string(prefix).unwrap());
                    let expected = format!("{}\n", execute_bytecode_for_host(&module).unwrap().join("\n"));
                    string_cases.push((module, "10000", expected));
                }
                for arguments in ["push_bool true\npush_string \"a\"", "push_string \"a\"\npush_number 1"] {
                    string_cases.push((format!("{base}{arguments}\ncall String.startsWith 2\nend"), "10000", "runtime-error\nscalar String.startsWith expected String arguments".into()));
                }
                string_cases.push((format!("{base}call String.startsWith 2\nend"), "10000", "runtime-error\nscalar stack underflow".into()));
                string_cases.push((format!("{base}call String.startsWith 1\nend"), "10000", "runtime-error\nunsupported scalar call: String.startsWith 1".into()));
                // Derive all whitespace scalars from the native contract, not from the .oox table.
                let whitespace: Vec<char> = (0..=0x10ffff).filter_map(char::from_u32)
                    .filter(|character| character.is_whitespace()).collect();
                assert_eq!(whitespace.len(), 25);
                let mut classification_inputs: Vec<String> = (0..128).map(|value| char::from_u32(value).unwrap().to_string()).collect();
                for character in &whitespace {
                    classification_inputs.push(character.to_string());
                    classification_inputs.push(char::from_u32(*character as u32 - 1).unwrap().to_string());
                    classification_inputs.push(char::from_u32(*character as u32 + 1).unwrap().to_string());
                }
                classification_inputs.extend([whitespace.iter().collect(), "\u{200b}".into(), "\u{feff}".into(), "\u{0667}".into(), "\u{ff17}".into(), "\u{e9}".into(), "\u{1f600}".into(), "ab".into(), "_x".into(), "12".into(), "\t x".into()]);
                let mut classification_module = base.to_string();
                for target in ["String.isDigit", "String.isIdentifierStart", "String.isIdentifierContinue", "String.isWhitespace"] {
                    for input in &classification_inputs {
                        classification_module.push_str(&format!("push_string {}\ncall {target} 1\ncall println 1\npop\n", serde_json::to_string(input).unwrap()));
                    }
                }
                classification_module.push_str("end");
                let classification_expected = format!("{}\n", execute_bytecode_for_host(&classification_module).unwrap().join("\n"));
                string_cases.push((classification_module, "10000", classification_expected));
                for input in ["0", "-0", "+0", "0000000000000000000000000", "42", "+00042", "-00042", "9223372036854775807", "-9223372036854775808", "9223372036854775806", "-9223372036854775807", "1000000000000000000", "-1000000000000000000", "0009223372036854775807", "-0009223372036854775808", "9223372036854775808", "-9223372036854775809", "10000000000000000000", "-10000000000000000000", "", "+", "-", " 42", "42 ", "4.2", "1e2", "0x2a", "--1", "+-1", "\u{0667}", "\u{ff17}", "1\0", "1\n", "99999999999999999999999999999"] {
                    let module = format!("{base}push_string {}\ncall Number.parse 1\ncall println 1\npop\nend", serde_json::to_string(input).unwrap());
                    let expected = match execute_bytecode_for_host(&module) {
                        Ok(output) => format!("{}\n", output.join("\n")),
                        Err(_) => "runtime-error\nscalar Number.parse requires an integer string".into(),
                    };
                    string_cases.push((module, "10000", expected));
                }
                let mut number_values = vec![i64::MIN, i64::MIN + 1, i64::MAX, i64::MAX - 1, 0, -1, 1, 10, -10, 100, -100, 42, -42];
                for exponent in 0..=18 {
                    let power = 10_i64.pow(exponent);
                    number_values.extend([power - 1, power, -power, -power + 1]);
                }
                number_values.sort_unstable();
                number_values.dedup();
                for number in number_values {
                    let module = format!("{base}push_number {number}\ncall Number.toString 1\ncall println 1\npop\nend");
                    let expected = format!("{}\n", execute_bytecode_for_host(&module).unwrap().join("\n"));
                    string_cases.push((module, "10000", expected));
                }
                for (target, argument, expected_type) in [("Number.parse", "push_number 42", "String"), ("Number.toString", "push_string \"42\"", "Number")] {
                    string_cases.push((format!("{base}{argument}\ncall {target} 1\nend"), "10000", format!("runtime-error\nscalar {target} expected {expected_type} argument")));
                    string_cases.push((format!("{base}call {target} 1\nend"), "10000", "runtime-error\nscalar stack underflow".into()));
                    string_cases.push((format!("{base}call {target} 0\nend"), "10000", format!("runtime-error\nunsupported scalar call: {target} 0")));
                }
                let standard_cases = cases.into_iter().chain(additional_cases).chain(string_cases)
                    .map(|(module, limit, expected)| (module, limit, "1024", "65536", expected));
                let buffer_cases = [
                    (format!("{base}call TokenBuffer.new 0\nstore_local buffer\npush_string \"\\u00e9\\ud83d\\ude00\"\nsend_local buffer append: 1\npop\npush_string \"\"\nsend_local buffer append: 1\npop\nload_local buffer\nsend join 0\ncall println 1\npop\nend"), "1", "3", "\u{e9}\u{1f600}\n\n".into()),
                    (format!("{base}call TokenBuffer.new 0\npop\ncall TokenBuffer.new 0\nend"), "1", "65536", "runtime-error\nscalar buffer allocation budget exceeded".into()),
                    (format!("{base}call TokenBuffer.new 0\nstore_local buffer\npush_string \"a\"\nsend_local buffer append: 1\npop\npush_string \"b\"\nsend_local buffer append: 1\npop\nload_local buffer\nsend join 0\ncall println 1\npop\nend"), "1", "3", "a\nb\n".into()),
                    (format!("{base}call TokenBuffer.new 0\nstore_local buffer\npush_string \"a\"\nsend_local buffer append: 1\npop\npush_string \"b\"\nsend_local buffer append: 1\nend"), "1", "2", "runtime-error\nscalar buffer character budget exceeded".into()),
                    (format!("{base}call TokenBuffer.new 0\nstore_local buffer\nlabel append\npush_string \"\"\nsend_local buffer append: 1\npop\njump append\nend"), "1", "2", "runtime-error\nscalar buffer character budget exceeded".into()),
                    (format!("{base}call TokenBuffer.new 0\nstore_local buffer\npush_bool false\nsend_local buffer append: 1\nend"), "1", "3", "runtime-error\nscalar buffer append expected String".into()),
                    (format!("{base}call TokenBuffer.new 0\nsend absent 0\nend"), "1", "3", "runtime-error\nunsupported scalar buffer selector: absent".into()),
                    (format!("{base}call TokenBuffer.new 0\nstore_local buffer\npush_string \"a\"\nsend_local buffer reset 1\nend"), "1", "3", "runtime-error\nscalar buffer message arity mismatch".into()),
                    (format!("{base}call TokenBuffer.new 0\nstore_local buffer\nsend_local buffer append: 1\nend"), "1", "3", "runtime-error\nscalar stack underflow".into()),
                    (format!("{base}end"), "0", "3", "runtime-error\nscalar buffer limit must be positive".into()),
                    (format!("{base}end"), "-1", "3", "runtime-error\nscalar buffer limit must be positive".into()),
                    (format!("{base}end"), "1", "0", "runtime-error\nscalar buffer character limit must be positive".into()),
                    (format!("{base}end"), "1", "-1", "runtime-error\nscalar buffer character limit must be positive".into()),
                ];
                let standard_resources = standard_cases.chain(resource_cases)
                    .map(|(module, limit, objects, output, expected)| (module, limit, objects, output, "1024", "65536", expected));
                let buffer_resources = buffer_cases.into_iter()
                    .map(|(module, buffers, characters, expected)| (module, "10000", "1024", "65536", buffers, characters, expected));
                let cursor_cases = [
                    (format!("{base}push_string \"\\u00e9\\ud83d\\ude00\"\ncall SourceCursor.new 1\nstore_local cursor\nload_local cursor\nsend next 0\ncall println 1\npop\nload_local cursor\nsend next 0\ncall println 1\npop\nload_local cursor\nsend next 0\ncall println 1\npop\nend"), "1", "2", "\u{e9}\n\u{1f600}\n\0\n".into()),
                    (format!("{base}push_string \"a\\r\\n\\r\\nb\\r\"\ncall TokenCursor.new 1\nsend remaining 0\ncall println 1\npop\nend"), "1", "7", "a\n\nb\r\n".into()),
                    (format!("{base}push_string \"\\n\"\ncall TokenCursor.new 1\nstore_local cursor\nload_local cursor\nsend isEmpty 0\ncall println 1\npop\nload_local cursor\nsend next 0\ncall println 1\npop\nload_local cursor\nsend isEmpty 0\ncall println 1\npop\nend"), "1", "1", "false\n\ntrue\n".into()),
                    (format!("{base}push_string \"\"\ncall SourceCursor.new 1\npop\npush_string \"\"\ncall TokenCursor.new 1\nend"), "1", "3", "runtime-error\nscalar cursor allocation budget exceeded".into()),
                    (format!("{base}push_string \"abc\"\ncall SourceCursor.new 1\nend"), "1", "2", "runtime-error\nscalar cursor character budget exceeded".into()),
                    (format!("{base}push_string \"abc\"\ncall TokenCursor.new 1\nend"), "1", "2", "runtime-error\nscalar cursor character budget exceeded".into()),
                    (format!("{base}push_bool false\ncall TokenCursor.new 1\nend"), "1", "3", "runtime-error\nscalar cursor constructor expected String".into()),
                    (format!("{base}call SourceCursor.new 1\nend"), "1", "3", "runtime-error\nscalar stack underflow".into()),
                    (format!("{base}push_string \"abc\"\ncall SourceCursor.new 1\nsend remaining 0\nend"), "1", "3", "runtime-error\nunsupported scalar cursor selector: remaining".into()),
                    (format!("{base}push_string \"abc\"\ncall TokenCursor.new 1\npush_bool false\nsend tokenAt: 1\nend"), "1", "3", "runtime-error\nscalar cursor offset expected Number".into()),
                    (format!("{base}push_string \"abc\"\ncall TokenCursor.new 1\nsend tokenAt: 0\nend"), "1", "3", "runtime-error\nscalar cursor message arity mismatch".into()),
                    (format!("{base}end"), "0", "3", "runtime-error\nscalar cursor limit must be positive".into()),
                    (format!("{base}end"), "-1", "3", "runtime-error\nscalar cursor limit must be positive".into()),
                    (format!("{base}end"), "1", "0", "runtime-error\nscalar cursor character limit must be positive".into()),
                    (format!("{base}end"), "1", "-1", "runtime-error\nscalar cursor character limit must be positive".into()),
                ];
                let standard_cursor_resources = standard_resources.chain(buffer_resources)
                    .map(|(module, limit, objects, output, buffers, characters, expected)| (module, limit, objects, output, buffers, characters, "1024", "65536", expected));
                let cursor_resources = cursor_cases.into_iter()
                    .map(|(module, cursors, cursor_characters, expected)| (module, "10000", "1024", "65536", "1024", "65536", cursors, cursor_characters, expected));
                let empty_array = format!("{base}call Json.array 0\ncall println 1\npop\nend");
                let append_empty = format!("{base}call Json.array 0\nstore_local array\npush_string \"\"\nsend_local array appendString: 1\npop\nload_local array\nsend encode 0\ncall println 1\npop\nend");
                let mut json_cases = vec![
                    (empty_array.clone(), "1", "2", "1", "[]\n".into()),
                    (empty_array.clone(), "1", "1", "1", "runtime-error\nscalar JSON character budget exceeded".into()),
                    (append_empty.clone(), "1", "4", "1", "[\"\"]\n".into()),
                    (append_empty.clone(), "1", "3", "1", "runtime-error\nscalar JSON character budget exceeded".into()),
                    (format!("{base}call Json.array 0\nstore_local array\npush_string \"\"\nsend_local array appendString: 1\npop\npush_string \"\"\nsend_local array appendString: 1\nend"), "1", "7", "1", "runtime-error\nscalar JSON item budget exceeded".into()),
                    (format!("{base}call Json.array 0\nstore_local array\npush_string \"\"\nsend_local array appendString: 1\npop\npush_string \"\"\nsend_local array appendString: 1\npop\nload_local array\ncall println 1\npop\nend"), "2", "7", "1", "[\"\",\"\"]\n".into()),
                    (format!("{base}call Json.array 0\nstore_local array\npush_string \"\\u00e9\\ud83d\\ude00\"\nsend_local array appendString: 1\npop\nload_local array\ncall println 1\npop\nend"), "1", "6", "1", "[\"\u{e9}\u{1f600}\"]\n".into()),
                    (format!("{base}call Json.array 0\nstore_local array\npush_string \"\\n\"\nsend_local array appendString: 1\nend"), "1", "5", "1", "runtime-error\nscalar JSON character budget exceeded".into()),
                    (format!("{base}call Json.array 0\nstore_local array\nload_local array\nsend_local array appendJson: 1\npop\nload_local array\ncall println 1\npop\nend"), "1", "4", "2", "[[]]\n".into()),
                    (format!("{base}call Json.array 0\nstore_local array\nload_local array\nsend_local array appendJson: 1\nend"), "1", "4", "1", "runtime-error\nscalar JSON depth budget exceeded".into()),
                    (format!("{base}call Json.array 0\nstore_local array\npush_number 1\nsend_local array appendString: 1\nend"), "1", "4", "1", "runtime-error\nscalar JSON append expected string".into()),
                    (format!("{base}call Json.array 0\nstore_local array\npush_bool true\nsend_local array appendNumber: 1\nend"), "1", "4", "1", "runtime-error\nscalar JSON append expected number".into()),
                    (format!("{base}call Json.array 0\nstore_local array\npush_string \"[]\"\nsend_local array appendJson: 1\nend"), "1", "4", "1", "runtime-error\nscalar JSON append expected json".into()),
                    (format!("{base}call Json.array 0\nstore_local array\nsend_local array appendString: 1\nend"), "1", "4", "1", "runtime-error\nscalar stack underflow".into()),
                    (format!("{base}call Json.array 0\nstore_local array\nsend_local array appendString: 0\nend"), "1", "4", "1", "runtime-error\nscalar JSON append arity mismatch".into()),
                    (format!("{base}call Json.array 0\npush_number 1\nsend encode 1\nend"), "1", "4", "1", "runtime-error\nscalar JSON encode arity mismatch".into()),
                    (format!("{base}call Json.array 0\nsend missing 0\nend"), "1", "4", "1", "runtime-error\nunsupported scalar JSON selector: missing".into()),
                    (format!("{base}call Json.array 0\nstore_local array\npush_string \"x\"\nsend_local array absent: 1\nend"), "1", "4", "1", "runtime-error\nunsupported scalar JSON selector: absent:".into()),
                    (empty_array.clone(), "0", "2", "1", "runtime-error\nscalar JSON item limit must be positive".into()),
                    (empty_array.clone(), "1", "0", "1", "runtime-error\nscalar JSON character limit must be positive".into()),
                    (empty_array.clone(), "1", "2", "0", "runtime-error\nscalar JSON depth limit must be positive".into()),
                    (empty_array, "1", "2", "-1", "runtime-error\nscalar JSON depth limit must be positive".into()),
                ];
                let empty_object = format!("{base}call Json.object 0\ncall println 1\npop\nend");
                let object_set = format!("{base}call Json.object 0\nstore_local value\npush_string \"a\"\npush_string \"x\"\nsend_local value setString:value: 2\npop\n");
                json_cases.extend([
                    (empty_object.clone(), "1", "2", "1", "{}\n".into()),
                    (empty_object, "1", "1", "1", "runtime-error\nscalar JSON character budget exceeded".into()),
                    (format!("{object_set}load_local value\nsend encode 0\ncall println 1\npop\nend"), "1", "9", "1", "{\"a\":\"x\"}\n".into()),
                    (format!("{object_set}end"), "1", "8", "1", "runtime-error\nscalar JSON character budget exceeded".into()),
                    (format!("{object_set}push_string \"a\"\npush_string \"\"\nsend_local value setString:value: 2\npop\nload_local value\ncall println 1\npop\nend"), "1", "9", "1", "{\"a\":\"\"}\n".into()),
                    (format!("{object_set}push_string \"b\"\npush_string \"\"\nsend_local value setString:value: 2\nend"), "1", "64", "1", "runtime-error\nscalar JSON item budget exceeded".into()),
                    (format!("{object_set}load_local value\npush_string \"missing\"\nsend string: 1\nend"), "1", "64", "1", "runtime-error\nscalar JSON field missing".into()),
                    (format!("{object_set}load_local value\npush_string \"a\"\nsend number: 1\nend"), "1", "64", "1", "runtime-error\nscalar JSON field expected number".into()),
                    (format!("{object_set}load_local value\nsend string: 0\nend"), "1", "64", "1", "runtime-error\nscalar JSON get arity mismatch".into()),
                    (format!("{object_set}push_string \"a\"\nsend_local value setString:value: 1\nend"), "1", "64", "1", "runtime-error\nscalar JSON set arity mismatch".into()),
                    (format!("{object_set}push_number 7\npush_string \"x\"\nsend_local value setString:value: 2\nend"), "1", "64", "1", "runtime-error\nscalar JSON key expected string".into()),
                    (format!("{object_set}push_string \"a\"\npush_bool false\nsend_local value setNumber:value: 2\nend"), "1", "64", "1", "runtime-error\nscalar JSON set expected number".into()),
                    (format!("{base}call Json.object 0\nstore_local value\npush_string \"x\"\nload_local value\nsend_local value setJson:value: 2\npop\nload_local value\ncall println 1\npop\nend"), "1", "8", "2", "{\"x\":{}}\n".into()),
                    (format!("{base}call Json.object 0\nstore_local value\npush_string \"x\"\nload_local value\nsend_local value setJson:value: 2\nend"), "1", "8", "1", "runtime-error\nscalar JSON depth budget exceeded".into()),
                    (format!("{base}call Json.object 0\nstore_local value\npush_string \"x\"\nload_local value\nsend_local value setJson:value: 2\npop\npush_string \"x\"\npush_string \"\"\nsend_local value setString:value: 2\npop\npush_string \"x\"\nload_local value\nsend_local value setJson:value: 2\npop\nload_local value\ncall println 1\npop\nend"), "1", "14", "2", "{\"x\":{\"x\":\"\"}}\n".into()),
                    (format!("{base}call Json.array 0\nstore_local value\ncall Json.object 0\nsend_local value appendJson: 1\npop\nload_local value\ncall println 1\npop\nend"), "1", "4", "2", "[{}]\n".into()),
                    (format!("{base}call Json.object 0\nstore_local value\npush_string \"\\u0000\\u00e9\\ud83d\\ude00\"\npush_string \"\\u0000\\n\"\nsend_local value setString:value: 2\npop\nload_local value\ncall println 1\npop\nend"), "1", "23", "1", "{\"\\u0000\u{e9}\u{1f600}\":\"\\u0000\\n\"}\n".into()),
                ]);
                let standard_json_resources = standard_cursor_resources.chain(cursor_resources)
                    .map(|(module, limit, objects, output, buffers, characters, cursors, cursor_characters, expected)| (module, limit, objects, output, buffers, characters, cursors, cursor_characters, "1024", "65536", "32", expected));
                let json_resources = json_cases.into_iter()
                    .map(|(module, items, json_characters, json_depth, expected)| (module, "10000", "1024", "65536", "1024", "65536", "1024", "65536", items, json_characters, json_depth, expected));
                let standard_allocation_resources = standard_json_resources.chain(json_resources)
                    .map(|(module, limit, objects, output, buffers, characters, cursors, cursor_characters, json_items, json_characters, json_depth, expected)| (module, limit, objects, output, buffers, characters, cursors, cursor_characters, json_items, json_characters, json_depth, "1024", expected));
                let allocation_cases = [
                    (format!("{base}call Json.object 0\npop\ncall Json.array 0\nend"), "1", "runtime-error\nscalar JSON allocation budget exceeded".into()),
                    (format!("{base}call Json.object 0\nstore_local value\npush_string \"x\"\nload_local value\nsend_local value setJson:value: 2\npop\nload_local value\npush_string \"x\"\nsend object: 1\nend"), "1", "runtime-error\nscalar JSON allocation budget exceeded".into()),
                    (format!("{base}call Json.array 0\npop\ncall Json.array 0\nend"), "1", "runtime-error\nscalar JSON allocation budget exceeded".into()),
                    (format!("{base}call Json.array 0\ncall println 1\npop\nend"), "1", "[]\n".into()),
                    (format!("{base}label allocate\ncall Json.array 0\npop\njump allocate\nend"), "2", "runtime-error\nscalar JSON allocation budget exceeded".into()),
                    (format!("{base}end"), "0", "runtime-error\nscalar JSON allocation limit must be positive".into()),
                    (format!("{base}end"), "-1", "runtime-error\nscalar JSON allocation limit must be positive".into()),
                    (format!("{base}call Json.array 0\npop\nconstruct Empty 0\ncall println 1\npop\nend\nclass Empty\nend_class"), "1", "<Object #1>\n".into()),
                ];
                let allocation_resources = allocation_cases.into_iter()
                    .map(|(module, allocations, expected)| (module, "10000", "1024", "65536", "1024", "65536", "1024", "65536", "1024", "65536", "32", allocations, expected));
                for (module, limit, objects, output, buffers, characters, cursors, cursor_characters, json_items, json_characters, json_depth, json_allocations, expected) in standard_allocation_resources.chain(allocation_resources) {
                    fs::write(&path, module).unwrap();
                    let settings = HashMap::from([
                        ("scalar.input".into(), path.to_string_lossy().into_owned()),
                        ("scalar.max_instruction_steps".into(), limit.into()),
                        ("scalar.max_stack_values".into(), "1024".into()),
                        ("scalar.max_stack_characters".into(), "262144".into()),
                        ("scalar.max_local_bindings".into(), "1024".into()),
                        ("scalar.max_local_characters".into(), "262144".into()),
                        ("scalar.max_call_depth".into(), "64".into()),
                        ("scalar.max_objects".into(), objects.into()),
                        ("scalar.max_output_characters".into(), output.into()),
                        ("scalar.max_buffers".into(), buffers.into()),
                        ("scalar.max_buffer_characters".into(), characters.into()),
                        ("scalar.max_cursors".into(), cursors.into()),
                        ("scalar.max_cursor_characters".into(), cursor_characters.into()),
                        ("scalar.max_json_items".into(), json_items.into()),
                        ("scalar.max_json_characters".into(), json_characters.into()),
                        ("scalar.max_json_depth".into(), json_depth.into()),
                        ("scalar.max_json_allocations".into(), json_allocations.into()),
                    ]);
                    let mut source_runtime = Runtime::with_options(
                        &runtime_program,
                        RuntimeOptions {
                            settings: settings.clone(),
                            ..RuntimeOptions::default()
                        },
                    );
                    match source_runtime.run_main().unwrap() {
                        Value::String(value) => assert_eq!(value, expected),
                        value => panic!("runtime returned {value:?}"),
                    }
                    let mut vm = BytecodeVm::parse(&runtime_bytecode, settings).unwrap();
                    assert_eq!(
                        vm.call("main", Vec::new()).unwrap(),
                        BytecodeValue::String(expected)
                    );
                }
                let stack_cases = [
                    (format!("{base}push_number 1\nend"), "1", "28", ""),
                    (format!("{base}push_number 1\nend"), "1", "27", "runtime-error\nscalar stack character budget exceeded"),
                    (format!("{base}push_string \"\\u00e9\"\ncall println 1\npop\nend"), "1", "30", "\u{e9}\n"),
                    (format!("{base}push_string \"\\u00e9\"\nend"), "1", "29", "runtime-error\nscalar stack character budget exceeded"),
                    (format!("{base}push_number 1\ncall helper 0\nend\nfn helper\npush_number 2\nreturn_value\nend"), "2", "55", "runtime-error\nscalar stack character budget exceeded"),
                    (format!("{base}end"), "0", "28", "runtime-error\nscalar stack value limit must be positive"),
                    (format!("{base}end"), "-1", "28", "runtime-error\nscalar stack value limit must be positive"),
                    (format!("{base}end"), "1", "0", "runtime-error\nscalar stack character limit must be positive"),
                    (format!("{base}end"), "1", "-1", "runtime-error\nscalar stack character limit must be positive"),
                ];
                let local_cases = [
                    (format!("{base}push_number 22\nstore_local x\npush_number 1\nstore_local x\npush_number 2\nstore_local y\nload_local x\ncall println 1\npop\nload_local y\ncall println 1\npop\nend"), "2", "60", "1\n2\n"),
                    (format!("{base}push_number 1\nstore_local x\nend"), "1", "30", ""),
                    (format!("{base}push_string \"\\u00e9\"\nstore_local x\nload_local x\ncall println 1\npop\nend"), "1", "32", "\u{e9}\n"),
                    (format!("{base}push_string \"\\u00e9\"\nstore_local x\nend"), "1", "31", "runtime-error\nscalar local character budget exceeded"),
                    (format!("{base}end"), "0", "30", "runtime-error\nscalar local binding limit must be positive"),
                    (format!("{base}end"), "-1", "30", "runtime-error\nscalar local binding limit must be positive"),
                    (format!("{base}end"), "1", "0", "runtime-error\nscalar local character limit must be positive"),
                    (format!("{base}end"), "1", "-1", "runtime-error\nscalar local character limit must be positive"),
                ];
                let storage_cases = stack_cases.into_iter().map(|(module, values, characters, expected)| (module, values, characters, "1024", "262144", expected))
                    .chain(local_cases.into_iter().map(|(module, bindings, characters, expected)| (module, "1024", "262144", bindings, characters, expected)));
                for (module, values, characters, bindings, local_characters, expected) in storage_cases {
                    fs::write(&path, module).unwrap();
                    let settings = HashMap::from([
                        ("scalar.input".into(), path.to_string_lossy().into_owned()),
                        ("scalar.max_stack_values".into(), values.into()),
                        ("scalar.max_stack_characters".into(), characters.into()),
                        ("scalar.max_local_bindings".into(), bindings.into()),
                        ("scalar.max_local_characters".into(), local_characters.into()),
                        ("scalar.max_instruction_steps".into(), "10000".into()),
                        ("scalar.max_call_depth".into(), "64".into()),
                        ("scalar.max_objects".into(), "1024".into()),
                        ("scalar.max_output_characters".into(), "65536".into()),
                        ("scalar.max_buffers".into(), "1024".into()),
                        ("scalar.max_buffer_characters".into(), "65536".into()),
                        ("scalar.max_cursors".into(), "1024".into()),
                        ("scalar.max_cursor_characters".into(), "65536".into()),
                        ("scalar.max_json_items".into(), "1024".into()),
                        ("scalar.max_json_characters".into(), "65536".into()),
                        ("scalar.max_json_depth".into(), "32".into()),
                        ("scalar.max_json_allocations".into(), "1024".into()),
                    ]);
                    let mut source = Runtime::with_options(&runtime_program, RuntimeOptions { settings: settings.clone(), ..RuntimeOptions::default() });
                    assert_eq!(source.run_main().unwrap(), Value::String(expected.into()));
                    let mut vm = BytecodeVm::parse(&runtime_bytecode, settings).unwrap();
                    assert_eq!(vm.call("main", Vec::new()).unwrap(), BytecodeValue::String(expected.into()));
                }
                fs::remove_file(path).unwrap();
            })
            .unwrap()
            .join()
            .unwrap();
    }

    #[test]
    fn unicode_codepoint_primitives_validate_scalar_boundaries_in_both_runtimes() {
        for point in [0, 1, 31, 32, 127, 128, 0xd7ff, 0xe000, 0xffff, 0x10000, 0x10ffff] {
            let source = format!("fn main() {{ println(String.codepoint(String.fromCodepoint({point}))); }}");
            let program = Parser::new(&source).unwrap().parse_program().unwrap();
            let mut runtime = Runtime::new(&program);
            runtime.run_main().unwrap();
            assert_eq!(runtime.output, vec![point.to_string()]);
            assert_eq!(execute_bytecode_for_host(&compiler_bytecode_for_host(&source).unwrap()).unwrap(), runtime.output);
        }
        for source in [
            "fn main() { String.codepoint(\"\"); }",
            "fn main() { String.codepoint(\"ab\"); }",
            "fn main() { String.codepoint(1); }",
            "fn main() { String.codepoint(); }",
            "fn main() { String.fromCodepoint(\"x\"); }",
            "fn main() { String.fromCodepoint(); }",
            "fn main() { String.fromCodepoint(55296); }",
            "fn main() { String.fromCodepoint(56319); }",
            "fn main() { String.fromCodepoint(56320); }",
            "fn main() { String.fromCodepoint(57343); }",
            "fn main() { String.fromCodepoint(1114112); }",
            "fn main() { String.fromCodepoint(9223372036854775807); }",
            "fn main() { String.fromCodepoint(Number.subtract(0, 1)); }",
        ] {
            let program = Parser::new(source).unwrap().parse_program().unwrap();
            assert!(Runtime::new(&program).run_main().is_err(), "{source}");
            assert!(execute_bytecode_for_host(&compiler_bytecode_for_host(source).unwrap()).is_err(), "{source}");
        }
    }

    fn object_state_expected() -> Vec<String> {
        ["1", "1", "2", "2", "3", "3", "4", "4", "5", "5"]
            .into_iter().map(str::to_owned).collect()
    }

    fn member_read_expected() -> Vec<String> {
        ["7", "text", "7", "7", "9", "7", "7", "enabled", "loop", "7", "9", "9", "7", "9"]
            .into_iter().map(str::to_owned).collect()
    }

    fn member_write_expected() -> Vec<String> {
        ["7", "9", "10", "11", "12", "return_value", "false", "4", "20", "4", "5", "4", "6", "31", "40"]
            .into_iter().map(str::to_owned).collect()
    }

    #[test]
    fn scalar_number_formatting_preserves_signed_integer_boundaries() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut program = crate::imports::load_import_program(&root.join("runtime/scalar-vm.oox")).unwrap();
        program.items.retain(|item| !matches!(item, Item::Function(function) if function.name == "main"));
        program.items.extend(Parser::new("fn main() { let vm = ScalarVm limit: 1000; println([vm execute: Config.get(\"test.module\")]); }").unwrap().parse_program().unwrap().items);
        let artifact = compiler_bytecode_summary(&program);
        let mut values = vec![i64::MIN, i64::MIN + 1, -1000000000000000000, -100, -10, -1, 0, 1, 9, 10, 99, 100, 1000000000000000000, i64::MAX - 1, i64::MAX];
        let mut state = 42u64;
        for _ in 0..32 {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            values.push(state as i64);
        }
        let body: String = values.iter().map(|value| format!("push_number {value}\ncall Number.toString 1\ncall println 1\npop\n")).collect();
        let expected: String = values.iter().map(|value| format!("{value}\n")).collect();
        let settings = HashMap::from([("test.module".into(), format!("oox-bytecode 1\nmodule numbers.oox\nentry main\nfn main\n{body}end"))]);
        let mut source = Runtime::with_options(&program, RuntimeOptions { settings: settings.clone(), ..RuntimeOptions::default() });
        source.run_main().unwrap();
        assert_eq!(source.output, vec![expected.clone()]);
        let mut vm = BytecodeVm::parse(&artifact, settings).unwrap();
        vm.call("main", vec![]).unwrap();
        assert_eq!(vm.output, vec![expected]);
        let optimized_steps = vm.instruction_steps;
        assert!(optimized_steps < 500000, "formatter parent instruction cost: {optimized_steps}");
        let old_powers = "let place = Number.subtract(0, 1); let exponent = power; while Number.isPositive(exponent) { let product = 0; let copies = 10; while Number.isPositive(copies) { product = Number.add(product, place); copies = Number.subtract(copies, 1); } place = product; exponent = Number.subtract(exponent, 1); }";
        let baseline_source = include_str!("../../../runtime/scalar-vm.oox").replace("let place = Number.parse([places next]);", old_powers);
        let baseline = Parser::new(&baseline_source).unwrap().parse_program().unwrap();
        program.items.retain(|item| !matches!(item, Item::Class(class) if class.name == "ScalarVm"));
        program.items.extend(baseline.items.into_iter().filter(|item| matches!(item, Item::Class(class) if class.name == "ScalarVm")));
        let mut baseline_vm = BytecodeVm::parse(&compiler_bytecode_summary(&program), vm.settings.clone()).unwrap();
        baseline_vm.call("main", vec![]).unwrap();
        assert_eq!(baseline_vm.output, vm.output);
        assert!(optimized_steps * 3 < baseline_vm.instruction_steps);
        eprintln!("formatter steps: optimized={optimized_steps}, previous={}", baseline_vm.instruction_steps);
    }

    #[test]
    fn scalar_unicode_primitives_validate_types_and_scalar_boundaries() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut program = crate::imports::load_import_program(&root.join("runtime/scalar-vm.oox")).unwrap();
        program.items.retain(|item| !matches!(item, Item::Function(function) if function.name == "main"));
        program.items.extend(Parser::new("fn main() { let vm = ScalarVm limit: 100; println([vm execute: Config.get(\"test.module\")]); }").unwrap().parse_program().unwrap().items);
        let artifact = compiler_bytecode_summary(&program);
        let mut cases = Vec::new();
        for point in [0, 65, 55295, 57344, 128512, 1114111] {
            cases.push((format!("push_number {point}\ncall String.fromCodepoint 1\ncall String.codepoint 1\ncall println 1\npop"), format!("{point}\n")));
        }
        for point in [i64::MIN, -1, 55296, 56320, 57343, 1114112, i64::MAX] {
            cases.push((format!("push_number {point}\ncall String.fromCodepoint 1"), "runtime-error\nscalar String.fromCodepoint requires a Unicode scalar".into()));
        }
        for (instructions, expected) in [
            ("push_string \"\"\ncall String.codepoint 1", "scalar String.codepoint requires one Unicode scalar"),
            ("push_string \"ab\"\ncall String.codepoint 1", "scalar String.codepoint requires one Unicode scalar"),
            ("push_number 1\ncall String.codepoint 1", "scalar String.codepoint expected String argument"),
            ("push_string \"a\"\ncall String.fromCodepoint 1", "scalar String.fromCodepoint expected Number argument"),
        ] {
            cases.push((instructions.into(), format!("runtime-error\n{expected}")));
        }
        for (instructions, expected) in cases {
            let settings = HashMap::from([("test.module".into(), format!("oox-bytecode 1\nmodule unicode.oox\nentry main\nfn main\n{instructions}\nend"))]);
            let mut source = Runtime::with_options(&program, RuntimeOptions { settings: settings.clone(), ..RuntimeOptions::default() });
            source.run_main().unwrap();
            assert_eq!(source.output, vec![expected.clone()]);
            let mut vm = BytecodeVm::parse(&artifact, settings).unwrap();
            vm.call("main", vec![]).unwrap();
            assert_eq!(vm.output, vec![expected]);
        }
    }

    #[test]
    fn scalar_import_metadata_is_bounded_informational_and_resets() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut program = crate::imports::load_import_program(&root.join("runtime/scalar-vm.oox")).unwrap();
        program.items.retain(|item| !matches!(item, Item::Function(function) if function.name == "main"));
        program.items.extend(Parser::new(r#"fn main() {
            let vm = ScalarVm limit: 100;
            println([vm execute: Config.get("test.module")]);
            println(vm.importRecords);
            println(vm.importCharacters);
            println([vm execute: "oox-bytecode 1\nmodule recovery.oox\nentry main\nfn main\nend"]);
            println(vm.importRecords);
            println(vm.importCharacters);
        }"#).unwrap().parse_program().unwrap().items);
        typecheck_program(&program).unwrap();
        let artifact = compiler_bytecode_summary(&program);
        for (record, expected, count, characters) in [
            ("import /does/not/exist.oox\n".to_string(), "", "1", "19"),
            ("import \n".to_string(), "runtime-error\ninvalid scalar import metadata", "0", "0"),
            ("import x\nimport x\n".to_string(), "runtime-error\nduplicate scalar import metadata", "1", "1"),
            ("import x\ry\n".to_string(), "runtime-error\ninvalid scalar import metadata", "0", "0"),
            (format!("import {}\n", "x".repeat(4096)), "", "1", "4096"),
            (format!("import {}\n", "x".repeat(4097)), "runtime-error\nscalar import record character budget exceeded", "0", "0"),
        ] {
            let settings = HashMap::from([("test.module".into(), format!("oox-bytecode 1\nmodule import.oox\n{record}entry main\nfn main\nend"))]);
            let expected: Vec<String> = [expected, count, characters, "", "0", "0"].into_iter().map(str::to_owned).collect();
            let mut source = Runtime::with_options(&program, RuntimeOptions { settings: settings.clone(), ..RuntimeOptions::default() });
            source.run_main().unwrap();
            assert_eq!(source.output, expected);
            let mut vm = BytecodeVm::parse(&artifact, settings).unwrap();
            vm.call("main", Vec::new()).unwrap();
            assert_eq!(vm.output, expected);
        }
    }

    #[test]
    fn scalar_debug_traces_validate_locations_and_reset() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let program = crate::imports::load_import_program(&root.join("runtime/debug-trace-driver.oox")).unwrap();
        typecheck_program(&program).unwrap();
        let mut source = Runtime::new(&program);
        source.run_main().unwrap();
        let expected: Vec<String> = [
            "runtime-error\nunsupported scalar instruction: unknown",
            "at helper pc 0 at src/library.oox:20\nat main pc 0 at src/main.oox:10",
            "runtime-error\nduplicate scalar debug function", "",
            "runtime-error\ninvalid scalar debug metadata",
            "runtime-error\ninvalid scalar debug metadata",
            "runtime-error\ninvalid scalar debug metadata",
            "runtime-error\nunsupported scalar instruction: unknown", "at main pc 0",
            "runtime-error\nunsupported scalar instruction: unknown",
            "at helper pc 0 at src/library.oox:20\nat main pc 0 at src/main.oox:10",
        ].into_iter().map(str::to_owned).collect();
        assert_eq!(source.output, expected);
        assert_eq!(execute_bytecode_for_host(&compiler_bytecode_summary(&program)).unwrap(), expected);
    }

    #[test]
    fn scalar_debug_metadata_budgets_accept_exact_boundaries() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut program = crate::imports::load_import_program(&root.join("runtime/scalar-vm.oox")).unwrap();
        program.items.retain(|item| !matches!(item, Item::Function(function) if function.name == "main"));
        program.items.extend(Parser::new(r#"fn main() {
            let vm = ScalarVm limit: 100;
            println([vm execute: Config.get("test.module")]);
            println(vm.debugRecords);
            println(vm.debugCharacters);
            println([vm stackTrace]);
        }"#).unwrap().parse_program().unwrap().items);
        typecheck_program(&program).unwrap();
        let artifact = compiler_bytecode_summary(&program);
        let header = "oox-bytecode 1\nmodule budget.oox\n";
        let trailer = "entry main\nfn main\nunknown\nend";
        let records: String = (0..1024).map(|index| format!("debug f{index} p 1\n")).collect();
        let record_characters: usize = (0..1024).map(|index| format!("f{index} p 1").len()).sum();
        let path = "x".repeat(4090);
        let locations: String = (0..16).map(|index| format!("debug f{index:02} {path} 1\n")).collect();
        let trace_path = "x".repeat(300);
        let cases = [
            (format!("{header}{records}{trailer}"), vec!["runtime-error\nunsupported scalar instruction: unknown".into(), "1024".into(), record_characters.to_string(), "at main pc 0".into()]),
            (format!("{header}{records}debug extra p 1\n{trailer}"), vec!["runtime-error\nscalar debug record limit exceeded".into(), "1024".into(), record_characters.to_string(), "".into()]),
            (format!("{header}{locations}{trailer}"), vec!["runtime-error\nunsupported scalar instruction: unknown".into(), "16".into(), "65536".into(), "at main pc 0".into()]),
            (format!("{header}{locations}debug extra p 1\n{trailer}"), vec!["runtime-error\nscalar debug character limit exceeded".into(), "16".into(), "65536".into(), "".into()]),
            (format!("{header}debug main {path} 1\n{trailer}"), vec!["runtime-error\nscalar debug record character limit exceeded".into(), "0".into(), "0".into(), "".into()]),
            (format!("{header}debug main {trace_path} 1\n{trailer}"), vec!["runtime-error\nunsupported scalar instruction: unknown".into(), "1".into(), "307".into(), format!("at main pc 0 at {}...:1", "x".repeat(256))]),
        ];
        for (module, expected) in cases {
            let settings = HashMap::from([("test.module".to_owned(), module)]);
            let mut source = Runtime::with_options(&program, RuntimeOptions { settings: settings.clone(), ..RuntimeOptions::default() });
            source.run_main().unwrap();
            assert_eq!(source.output, expected);
            assert_eq!(execute_bytecode_for_host_with_settings(&artifact, settings).unwrap(), expected);
        }
    }

    #[test]
    fn scalar_stack_traces_preserve_callers_bound_output_and_reset() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let program = crate::imports::load_import_program(&root.join("runtime/stack-trace-driver.oox")).unwrap();
        typecheck_program(&program).unwrap();
        let mut source = Runtime::new(&program);
        source.run_main().unwrap();
        let expected: Vec<String> = [
            "runtime-error\nunsupported scalar instruction: unknown",
            "at leaf pc 2\nat helper pc 0\nat main pc 0",
            "at leaf pc 2\nat helper pc 0\nat main pc 0",
            "", "", "runtime-error\nunknown scalar label: nowhere", "",
            "runtime-error\nunsupported scalar instruction: unknown", "at main pc 2",
            "runtime-error\nscalar call depth exceeded", "33", "...",
            "runtime-error\nunsupported scalar instruction: unknown", "true",
            "runtime-error\nscalar instruction budget exceeded", "at main pc 2",
        ].into_iter().map(str::to_owned).collect();
        assert_eq!(source.output, expected);
        assert_eq!(execute_bytecode_for_host(&compiler_bytecode_summary(&program)).unwrap(), expected);
    }

    #[test]
    fn scalar_local_updates_and_budgets_release_across_frames() {
        let mut program = Parser::new(include_str!("../../../runtime/scalar-vm.oox")).unwrap().parse_program().unwrap();
        program.items.retain(|item| !matches!(item, Item::Function(function) if function.name == "main"));
        let mut codec = Parser::new(include_str!("../../../runtime/json-string-codec.oox")).unwrap().parse_program().unwrap();
        codec.items.retain(|item| !matches!(item, Item::Function(function) if function.name == "main"));
        program.items.extend(codec.items);
        program.items.extend(Parser::new(include_str!("../../../runtime/local-budget-driver.oox")).unwrap().parse_program().unwrap().items);
        typecheck_program(&program).unwrap();
        let mut source = Runtime::new(&program);
        source.run_main().unwrap();
        assert_eq!(source.output, local_budget_expected());
        assert_eq!(execute_bytecode_for_host(&compiler_bytecode_summary(&program)).unwrap(), source.output);
    }

    fn local_budget_expected() -> Vec<String> {
        ["2\n", "runtime-error\nscalar instruction budget exceeded", "1", "30", "1", "30",
         "runtime-error\nscalar local character budget exceeded", "1", "30", "{\"kind\":\"number\",\"value\":1}",
         "runtime-error\nscalar local binding budget exceeded", "1", "2\n",
         "runtime-error\nscalar local binding budget exceeded", "runtime-error\nscalar local character budget exceeded",
         "1\n", "0", "0", "runtime-error\nscalar local binding budget exceeded",
         "runtime-error\nscalar local binding limit must be positive", "runtime-error\nscalar local character limit must be positive", "2\n"]
            .into_iter().map(str::to_owned).collect()
    }

    #[test]
    fn scalar_stack_budgets_release_and_reset_across_frames() {
        let mut program = Parser::new(include_str!("../../../runtime/scalar-vm.oox")).unwrap().parse_program().unwrap();
        program.items.retain(|item| !matches!(item, Item::Function(function) if function.name == "main"));
        let mut codec = Parser::new(include_str!("../../../runtime/json-string-codec.oox")).unwrap().parse_program().unwrap();
        codec.items.retain(|item| !matches!(item, Item::Function(function) if function.name == "main"));
        program.items.extend(codec.items);
        program.items.extend(Parser::new(include_str!("../../../runtime/stack-budget-driver.oox")).unwrap().parse_program().unwrap().items);
        typecheck_program(&program).unwrap();
        let mut source = Runtime::new(&program);
        source.run_main().unwrap();
        assert_eq!(source.output, stack_budget_expected());
        assert_eq!(execute_bytecode_for_host(&compiler_bytecode_summary(&program)).unwrap(), source.output);
    }

    fn stack_budget_expected() -> Vec<String> {
        ["", "0", "0", "runtime-error\nscalar stack character budget exceeded", "0", "0",
         "runtime-error\nscalar stack value budget exceeded", "1", "", "2\n",
         "runtime-error\nscalar stack value budget exceeded", "1\n", "0", "0", "1\n",
         "runtime-error\nscalar stack value limit must be positive",
         "runtime-error\nscalar stack character limit must be positive", ""]
            .into_iter().map(str::to_owned).collect()
    }

    #[test]
    fn selector_argument_presence_and_prefixes_preserve_dispatch() {
        let program = Parser::new(include_str!("../../../fixtures/runtime-selector-boundary-program.oox")).unwrap().parse_program().unwrap();
        typecheck_program(&program).unwrap();
        let mut runtime = Runtime::new(&program);
        runtime.run_main().unwrap();
        assert_eq!(runtime.output, vec!["7", "8", "10", "9", "one", "two"]);
        assert_eq!(execute_bytecode_for_host(&compiler_bytecode_summary(&program)).unwrap(), runtime.output);
        let receiver = runtime.construct_object("SelectorNames", vec![]).unwrap();
        assert!(runtime.notify_object_delegate("test", &receiver, "next:", vec![]).unwrap_err().to_string().contains("expected 1 arguments, got 0"));
        assert!(runtime.notify_object_delegate("test", &receiver, "next", vec![("value", Value::Number(1))]).unwrap_err().to_string().contains("expected 0 arguments, got 1"));
        assert!(runtime.notify_object_delegate("test", &receiver, "nextText", vec![]).is_err());
    }

    #[test]
    fn bare_constructors_respect_local_and_parameter_bindings() {
        let program = Parser::new(include_str!("../../../fixtures/runtime-bare-constructor-program.oox")).unwrap().parse_program().unwrap();
        typecheck_program(&program).unwrap();
        let mut runtime = Runtime::new(&program);
        runtime.run_main().unwrap();
        assert_eq!(runtime.output, vec!["11", "11", "3", "7", "3"]);
        assert_eq!(execute_bytecode_for_host(&compiler_bytecode_summary(&program)).unwrap(), runtime.output);
    }

    #[test]
    fn constructors_reject_missing_and_extra_initializer_arguments() {
        let program = Parser::new("class Needs { init seed: Number {} } fn main() { let value = Needs; }").unwrap().parse_program().unwrap();
        assert!(typecheck_program(&program).unwrap_err().to_string().contains("expected 1 arguments, got 0"));
        let mut runtime = Runtime::new(&program);
        assert!(runtime.run_main().unwrap_err().to_string().contains("expected 1 arguments, got 0"));
        assert!(runtime.construct_object("Needs", vec![("seed".to_owned(), Value::Number(1)), ("extra".to_owned(), Value::Number(2))]).unwrap_err().to_string().contains("expected 1 arguments, got 2"));
        assert!(execute_bytecode_for_host(&compiler_bytecode_summary(&program)).is_err());
    }

    #[test]
    fn member_writes_preserve_aliases_and_rhs_before_target_order() {
        let program = Parser::new(include_str!("../../../fixtures/runtime-member-write-program.oox")).unwrap().parse_program().unwrap();
        typecheck_program(&program).unwrap();
        let mut runtime = Runtime::new(&program);
        runtime.run_main().unwrap();
        assert_eq!(runtime.output, member_write_expected());
        assert_eq!(execute_bytecode_for_host(&compiler_bytecode_summary(&program)).unwrap(), runtime.output);
    }

    #[test]
    fn field_assignment_errors_do_not_insert_missing_fields() {
        let program = Parser::new(r#"
            class Checked {
                var number: Number = 0;
                msg fail { self.missing = 7; }
                msg nonobject { self.number.missing = 7; }
            }
            fn main() {}
        "#).unwrap().parse_program().unwrap();
        let mut source = Runtime::new(&program);
        let receiver = source.construct_object("Checked", vec![]).unwrap();
        assert!(source.notify_object_delegate("test", &receiver, "fail", vec![]).is_err());
        assert!(source.notify_object_delegate("test", &receiver, "nonobject", vec![]).is_err());
        let Value::Object(object) = receiver else { panic!("expected object"); };
        assert_eq!(object.fields.borrow().get("number"), Some(&Value::Number(0)));
        assert!(!object.fields.borrow().contains_key("missing"));
        let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::new()).unwrap();
        let receiver = vm.construct_bytecode_object("Checked", vec![]).unwrap();
        assert!(vm.send_bytecode_message(receiver.clone(), "fail", vec![]).is_err());
        assert!(vm.send_bytecode_message(receiver.clone(), "nonobject", vec![]).is_err());
        assert_eq!(vm.bytecode_object_field(receiver.clone(), "number").unwrap(), BytecodeValue::Number(0));
        assert!(vm.bytecode_object_field(receiver, "missing").is_err());
    }

    #[test]
    fn member_reads_match_native_bytecode_and_typecheck() {
        let program = Parser::new(include_str!("../../../fixtures/runtime-member-read-program.oox")).unwrap().parse_program().unwrap();
        typecheck_program(&program).unwrap();
        let mut runtime = Runtime::new(&program);
        runtime.run_main().unwrap();
        assert_eq!(runtime.output, member_read_expected());
        assert_eq!(execute_bytecode_for_host(&compiler_bytecode_summary(&program)).unwrap(), runtime.output);
    }

    #[test]
    fn borrowed_scalars_can_be_copied_returned_and_stored() {
        compiler_typecheck_for_host(r#"
            class ScalarBox {
                var number: Number = 0;
                var enabled: Bool = false;
                init number: &Number enabled: &Bool {
                    self.number = number;
                    self.enabled = enabled;
                }
            }
            fn copyNumber(value: &Number) -> Number { return value; }
            fn copyBool(value: &Bool) -> Bool { let alias = value; return alias; }
            fn consume(number: Number, enabled: Bool) {}
            fn forward(value: &ScalarBox) {
                consume(value.number, value.enabled);
                let alias = value.number;
                consume(alias, value.enabled);
            }
            fn main() {}
        "#).unwrap();
    }

    #[test]
    fn borrowed_owning_fields_cannot_escape_through_reads() {
        for (field, ty) in [("title", "String"), ("child", "Child")] {
            let source = format!("class Child {{}} class Holder {{ var {field}: {ty}; }} fn escape(value: &Holder) -> {ty} {{ return value.{field}; }} fn main() {{}}");
            assert_eq!(compiler_typecheck_for_host(&source).unwrap_err(), "cannot return borrowed value `value`");
        }
    }

    #[test]
    fn source_object_state_matches_bytecode_across_nested_calls_and_aliases() {
        let program = Parser::new(include_str!("../../../fixtures/runtime-object-state-program.oox")).unwrap().parse_program().unwrap();
        let mut runtime = Runtime::new(&program);
        runtime.run_main().unwrap();
        assert_eq!(runtime.output, object_state_expected());
        assert_eq!(execute_bytecode_for_host(&compiler_bytecode_summary(&program)).unwrap(), runtime.output);
    }

    #[test]
    fn source_delegate_callbacks_preserve_state_and_object_identity() {
        let program = Parser::new(r#"
            class Observer {
                var count: Number = 0;
                msg changed value: Number {
                    self.count = Number.add(self.count, value);
                }
            }
        "#).unwrap().parse_program().unwrap();
        let mut runtime = Runtime::new(&program);
        let observer = runtime.construct_object("Observer", vec![]).unwrap();
        let alias = observer.clone();
        let separate = runtime.construct_object("Observer", vec![]).unwrap();
        assert_eq!(observer, alias);
        assert_ne!(observer, separate);
        for value in [2, 3] {
            runtime.notify_object_delegate("test delegate", &observer, "changed:", vec![("value", Value::Number(value))]).unwrap();
        }
        let Value::Object(object) = alias else { panic!("expected object"); };
        assert_eq!(object.fields.borrow().get("count"), Some(&Value::Number(5)));
        object.fields.borrow_mut().insert("cycle".into(), observer.clone());
        assert_eq!(observer, Value::Object(object.clone()));
        assert!(format!("{observer:?}").contains("Observer"));
        object.fields.borrow_mut().remove("cycle");
    }

    #[test]
    fn source_local_self_rebinding_does_not_replace_the_callers_receiver() {
        let program = Parser::new(r#"
            class RedirectCounter {
                var count: Number = 0;
                init seed: Number { self.count = seed; }
                msg redirect replacement: RedirectCounter -> Number {
                    self = replacement;
                    self.count = Number.add(self.count, 1);
                    return self.count;
                }
            }
            fn main() {
                let first = RedirectCounter seed: 0;
                let second = RedirectCounter seed: 10;
                println([first redirect: second]);
                println(first.count);
                println(second.count);
            }
        "#).unwrap().parse_program().unwrap();
        let mut runtime = Runtime::new(&program);
        runtime.run_main().unwrap();
        assert_eq!(runtime.output, vec!["11", "0", "11"]);
        assert_eq!(execute_bytecode_for_host(&compiler_bytecode_summary(&program)).unwrap(), runtime.output);
    }

    #[test]
    fn self_rebinding_initializer_and_rhs_forms_preserve_receiver_identity() {
        let program = Parser::new(include_str!("../../../fixtures/runtime-self-rebinding-program.oox")).unwrap().parse_program().unwrap();
        typecheck_program(&program).unwrap();
        let mut runtime = Runtime::new(&program);
        runtime.run_main().unwrap();
        assert_eq!(runtime.output, vec!["3", "10", "11", "3", "11", "12", "3", "12", "21", "3", "31", "3"]);
        assert_eq!(execute_bytecode_for_host(&compiler_bytecode_summary(&program)).unwrap(), runtime.output);
    }

    #[test]
    fn source_object_mutation_before_method_failure_is_visible_to_aliases() {
        let program = Parser::new(r#"
            class FailingCounter {
                var count: Number = 0;
                msg fail -> Number {
                    self.count = 7;
                    return Number.parse("invalid");
                }
            }
            fn main() {}
        "#).unwrap().parse_program().unwrap();
        let mut runtime = Runtime::new(&program);
        let value = runtime.construct_object("FailingCounter", vec![]).unwrap();
        assert!(runtime.notify_object_delegate("test", &value, "fail", vec![]).is_err());
        let Value::Object(object) = value else { panic!("expected object"); };
        assert_eq!(object.fields.borrow().get("count"), Some(&Value::Number(7)));
        let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::new()).unwrap();
        let receiver = vm.construct_bytecode_object("FailingCounter", vec![]).unwrap();
        assert!(vm.send_bytecode_message(receiver.clone(), "fail", vec![]).is_err());
        assert_eq!(vm.bytecode_object_field(receiver, "count").unwrap(), BytecodeValue::Number(7));
    }

    #[test]
    fn oox_json_syntax_parser_runs_as_compiler_produced_scalar_child() {
        thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(|| {
            let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
            let compiler = Parser::new(include_str!("../../../compiler/ooxc.oox")).unwrap().parse_program().unwrap();
            let mut compiler_vm = BytecodeVm::parse(&compiler_bytecode_summary(&compiler), HashMap::from([
                ("compiler.mode".into(), "bytecode-value".into()),
                ("compiler.input".into(), root.join("runtime/json-syntax-parser-driver.oox").to_string_lossy().into_owned()),
                ("runtime.max_instruction_steps".into(), "50000000".into()),
            ])).unwrap();
            compiler_vm.max_call_depth = 256;
            let BytecodeValue::String(child) = compiler_vm.call("main", vec![]).unwrap() else { panic!("compiler did not return bytecode"); };
            assert!(!child.contains("compiler-error\n"), "{child}");
            assert_eq!(child.lines().filter(|line| *line == "fn main").count(), 1);
            let expected = format!("{}\n", run_json_syntax_parser_driver(include_str!("../../../runtime/json-syntax-parser-driver.oox")).join("\n"));
            let mut runtime = crate::imports::load_import_program(&root.join("runtime/scalar-vm.oox")).unwrap();
            runtime.items.retain(|item| !matches!(item, Item::Function(function) if function.name == "main"));
            runtime.items.extend(Parser::new("fn main() { let vm = ScalarVm limit: 100000; println([vm execute: Config.get(\"test.module\")]); }").unwrap().parse_program().unwrap().items);
            let settings = HashMap::from([
                ("test.module".into(), child),
                ("runtime.max_instruction_steps".into(), "50000000".into()),
            ]);
            let mut source = Runtime::with_options(&runtime, RuntimeOptions { settings: settings.clone(), ..RuntimeOptions::default() });
            source.run_main().unwrap();
            assert_eq!(source.output, vec![expected.clone()]);
            let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&runtime), settings).unwrap();
            vm.call("main", vec![]).unwrap();
            assert_eq!(vm.output, vec![expected]);
        }).unwrap().join().unwrap();
    }

    fn run_json_syntax_parser_driver(driver: &str) -> Vec<String> {
        let mut program = Parser::new(include_str!("../../../runtime/json-string-codec.oox")).unwrap().parse_program().unwrap();
        program.items.extend(Parser::new(include_str!("../../../runtime/json-syntax-parser.oox")).unwrap().parse_program().unwrap().items);
        program.items.retain(|item| !matches!(item, Item::Function(function) if function.name == "main"));
        program.items.extend(Parser::new(driver).unwrap().parse_program().unwrap().items);
        typecheck_program(&program).unwrap();
        let mut runtime = Runtime::new(&program);
        runtime.run_main().unwrap();
        assert_eq!(execute_bytecode_for_host(&compiler_bytecode_summary(&program)).unwrap(), runtime.output);
        runtime.output
    }

    fn json_syntax_input_setup(input: &str) -> String {
        let mut setup = "let input = \"\";".to_string();
        for character in input.chars() {
            setup.push_str(&format!("input = String.concat(input, String.fromCodepoint({}));", u32::from(character)));
        }
        setup
    }

    #[test]
    fn oox_json_syntax_parser_accepts_complete_json_grammar() {
        for input in ["null", "true", "false", "0", "-0", "123", "-123", "1.25", "-0.2e+12", "9E-3", r#""\uD83D\uDE00""#, "[]", "{}", r#" [null,true,false,1.5,{"a":"\u0061"}] "#, r#"{"z":1,"a":2,"z":3}"#, "\t\r\n [ 1 , 2 ] \n"] {
            let driver = format!("fn main() {{ let parser = JsonSyntaxParser characters: 65536 items: 1024 depth: 32; {} println([parser parse: input]); println([parser diagnostic]); }}", json_syntax_input_setup(input));
            let output = run_json_syntax_parser_driver(&driver);
            assert_eq!(output[1], "", "{input:?}");
            assert_eq!(serde_json::from_str::<JsonValue>(&output[0]).unwrap(), serde_json::from_str::<JsonValue>(input).unwrap(), "{input:?}");
        }
    }

    #[test]
    fn oox_json_syntax_parser_rejects_invalid_grammar_and_recovers() {
        for input in ["", " ", "nul", "True", "falsex", "+1", "01", "-01", "-", ".1", "1.", "1e", "1e+", "1e--2", "NaN", "Infinity", "[]x", "{}{}", "[1,]", "[,1]", "[1 2]", "[", "{", "{a:1}", "{\"a\" 1}", "{\"a\":}", "{\"a\":1,}", "[}", "{]", "\u{a0}null", "\"\\q\"", "\"\\ud800\""] {
            let driver = format!("fn main() {{ let parser = JsonSyntaxParser characters: 65536 items: 1024 depth: 32; {} println([parser parse: input]); println([parser diagnostic]); println([parser parse: \"[true]\"]); println([parser diagnostic]); }}", json_syntax_input_setup(input));
            let output = run_json_syntax_parser_driver(&driver);
            assert_eq!(output[0], "", "{input:?}");
            assert!(!output[1].is_empty(), "{input:?}");
            assert_eq!(output[2..], ["[true]", ""], "{input:?}");
        }
    }

    #[test]
    fn oox_json_syntax_parser_enforces_exact_resource_limits() {
        for (characters, items, depth, input, succeeds) in [
            (5, 2, 1, "[1,2]", true), (4, 2, 1, "[1,2]", false),
            (20, 1, 1, "[1,2]", false), (20, 2, 2, "[[1]]", true),
            (20, 1, 2, "[[1]]", false), (20, 2, 1, "[[1]]", false),
            (2, 1, 1, "[]", true), (2, 1, 1, "{}", true),
            (7, 1, 1, "{\"a\":1}", true), (20, 1, 1, "{\"a\":1,\"a\":2}", false),
            (0, 1, 1, "0", false), (1, 0, 1, "0", false),
            (1, 1, 0, "0", false), (1, 1, 65, "0", false),
        ] {
            let driver = format!("fn main() {{ let parser = JsonSyntaxParser characters: {characters} items: {items} depth: {depth}; println([parser parse: {}]); println([parser diagnostic]); }}", serde_json::to_string(input).unwrap());
            let output = run_json_syntax_parser_driver(&driver);
            assert_eq!(!output[0].is_empty(), succeeds, "{input:?}: {output:?}");
            assert_eq!(output[1].is_empty(), succeeds, "{input:?}: {output:?}");
        }
        let driver = "fn main() { let parser = JsonSyntaxParser characters: 3 items: 1 depth: 1; println([parser parse: String.concat(\"\\\"\", String.concat(String.fromCodepoint(128512), \"\\\"\"))]); println([parser diagnostic]); }";
        let output = run_json_syntax_parser_driver(driver);
        assert_eq!(output, vec!["\"\u{1f600}\"", ""]);
    }

    fn run_json_string_codec_driver(driver: &str) -> Vec<String> {
        let mut program = Parser::new(include_str!("../../../runtime/json-string-codec.oox")).unwrap().parse_program().unwrap();
        program.items.retain(|item| !matches!(item, Item::Function(function) if function.name == "main"));
        program.items.extend(Parser::new(driver).unwrap().parse_program().unwrap().items);
        let mut runtime = Runtime::new(&program);
        runtime.run_main().unwrap();
        let bytecode = compiler_bytecode_summary(&program);
        assert_eq!(execute_bytecode_for_host(&bytecode).unwrap(), runtime.output);
        runtime.output
    }

    #[test]
    fn oox_json_string_codec_matches_json_encoding_and_decoding() {
        let mut inputs = vec![String::new(), "quote \" slash / backslash \\".into(), "\u{e9}\u{1f600}\u{2028}\u{2029}\u{10ffff}".into()];
        inputs.extend((0..=31).map(|point| char::from_u32(point).unwrap().to_string()));
        for input in inputs {
            let mut setup = "let text = \"\";".to_string();
            for character in input.chars() {
                setup.push_str(&format!("text = String.concat(text, String.fromCodepoint({}));", u32::from(character)));
            }
            let encoded = serde_json::to_string(&input).unwrap();
            let driver = format!("fn main() {{ let codec = JsonStringCodec characters: 65536; {setup} println([codec quote: text]); println([codec diagnostic]); println([codec decode: {}]); println([codec diagnostic]); }}", serde_json::to_string(&encoded).unwrap());
            assert_eq!(run_json_string_codec_driver(&driver), vec![encoded, "".into(), input, "".into()]);
        }
        for literal in [r#""\/\"\\\b\f\n\r\t""#, r#""\u0000\u001f\u00E9\uFFFF""#, r#""\uD800\uDC00""#, r#""\uDBFF\uDFFF""#, r#""\ud83d\ude00""#, r#""\ud7ff\ue000""#] {
            let expected: String = serde_json::from_str(literal).unwrap();
            let driver = format!("fn main() {{ let codec = JsonStringCodec characters: 65536; println([codec decode: {}]); println([codec diagnostic]); }}", serde_json::to_string(literal).unwrap());
            assert_eq!(run_json_string_codec_driver(&driver), vec![expected, "".into()]);
        }
    }

    #[test]
    fn oox_json_string_codec_rejects_malformed_strings_and_recovers() {
        let mut literals = vec!["".to_string(), "null".into(), "\"".into(), "\"x".into(), "\"x\\".into(), "\"\\q\"".into(), "\"\\U0000\"".into(), "\"\\u0\"".into(), "\"\\u00xz\"".into(), "\"\\ud800\"".into(), "\"\\ud800x\"".into(), "\"\\ud800\\n\"".into(), "\"\\ud800\\u0000\"".into(), "\"\\ud800\\ud800\"".into(), "\"\\udc00\"".into(), "\"\\udfff\"".into(), "\"x\"tail".into(), "\"x\" \"y\"".into()];
        literals.extend((0..=31).map(|point| format!("\"{}\"", char::from_u32(point).unwrap())));
        for literal in literals {
            assert!(serde_json::from_str::<String>(&literal).is_err());
            let mut setup = "let text = \"\";".to_string();
            for character in literal.chars() {
                setup.push_str(&format!("text = String.concat(text, String.fromCodepoint({}));", u32::from(character)));
            }
            let driver = format!("fn main() {{ let codec = JsonStringCodec characters: 65536; {setup} println([codec decode: text]); println([codec diagnostic]); println([codec quote: \"ok\"]); println([codec diagnostic]); }}");
            let output = run_json_string_codec_driver(&driver);
            assert_eq!(output[0], "", "{literal:?}");
            assert!(!output[1].is_empty(), "{literal:?}");
            assert_eq!(output[2..], ["\"ok\"", ""], "{literal:?}");
        }
    }

    #[test]
    fn oox_json_string_codec_enforces_exact_character_limits() {
        for (limit, expression, expected) in [
            (2, "[codec quote: \"\"]", "\"\""),
            (3, "[codec quote: \"x\"]", "\"x\""),
            (2, "[codec quote: \"x\"]", ""),
            (8, "[codec quote: String.fromCodepoint(0)]", "\"\\u0000\""),
            (7, "[codec quote: String.fromCodepoint(0)]", ""),
            (8, "[codec decode: \"\\\"\\\\u0061\\\"\"]", "a"),
            (7, "[codec decode: \"\\\"\\\\u0061\\\"\"]", ""),
            (14, "[codec decode: \"\\\"\\\\ud83d\\\\ude00\\\"\"]", "\u{1f600}"),
            (13, "[codec decode: \"\\\"\\\\ud83d\\\\ude00\\\"\"]", ""),
            (0, "[codec quote: \"\"]", ""),
        ] {
            let driver = format!("fn main() {{ let codec = JsonStringCodec characters: {limit}; println({expression}); println([codec diagnostic]); }}");
            let output = run_json_string_codec_driver(&driver);
            assert_eq!(output[0], expected);
            assert_eq!(output[1].is_empty(), !expected.is_empty());
        }
    }

    #[test]
    fn string_order_matches_unicode_scalar_lexicographic_order_in_both_runtimes() {
        for (left, right, expected) in [
            ("", "", 0), ("", "a", -1), ("a", "", 1),
            ("a", "aa", -1), ("z", "a", 1),
            ("z", "\u{e9}", -1), ("\u{e9}", "\u{1f600}", -1),
            ("\u{1f600}", "\u{1f600}", 0),
        ] {
            let source = format!("fn main() {{ println(String.compare({}, {})); }}", serde_json::to_string(left).unwrap(), serde_json::to_string(right).unwrap());
            let program = Parser::new(&source).unwrap().parse_program().unwrap();
            let mut runtime = Runtime::new(&program);
            runtime.run_main().unwrap();
            assert_eq!(runtime.output, vec![expected.to_string()]);
            let bytecode = compiler_bytecode_for_host(&source).unwrap();
            assert_eq!(execute_bytecode_for_host(&bytecode).unwrap(), runtime.output);
        }
        let bytecode = "oox-bytecode 1\nmodule order.oox\nentry main\nfn main\npush_string \"\\u0000\"\npush_string \"\\n\"\ncall String.compare 2\ncall println 1\npop\nend";
        assert_eq!(execute_bytecode_for_host(bytecode).unwrap(), vec!["-1"]);
        for source in ["fn main() { String.compare(1, \"a\"); }", "fn main() { String.compare(\"a\"); }"] {
            let program = Parser::new(source).unwrap().parse_program().unwrap();
            assert!(Runtime::new(&program).run_main().is_err());
            let bytecode = compiler_bytecode_for_host(source).unwrap();
            assert!(execute_bytecode_for_host(&bytecode).is_err());
        }
    }

    #[test]
    fn compiler_delimiter_scans_terminate_and_recover_in_source_execution() {
        let mut program = Parser::new(include_str!("../../../compiler/ooxc.oox")).unwrap().parse_program().unwrap();
        program.items.retain(|item| !matches!(item, Item::Function(function) if function.name == "main"));
        let driver = Parser::new(include_str!("../../../compiler/bootstrap-delimiter-scan.oox")).unwrap().parse_program().unwrap();
        program.items.extend(driver.items);
        let mut runtime = Runtime::with_options(&program, RuntimeOptions {
            settings: HashMap::from([
                ("runtime.max_instruction_steps".into(), "200000".into()),
                ("runtime.max_execution_ms".into(), "3000".into()),
            ]),
            ..RuntimeOptions::default()
        });
        runtime.run_main().unwrap();
        assert_eq!(runtime.output, vec!["semicolon\nident tail", "", "", "unterminated bytecode call", "", "unterminated bytecode call", "", "expected opening parenthesis for bytecode call", "ident after", "", "", "unterminated bytecode message", "ident final", "true", ""]);
    }

    #[test]
    fn json_alias_mutation_and_nested_snapshots_match_source_and_bytecode() {
        let source = r#"
            fn change(payload: &mut Json) {
                [payload setString: "name" value: "function"];
            }
            fn main() {
                let payload = Json.object();
                [payload setString: "name" value: "before"];
                let alias = payload;
                [alias setNumber: "n" value: 7];
                change(payload);
                let holder = Json.object();
                [holder setJson: "snapshot" value: payload];
                [payload setString: "name" value: "after"];
                println([holder encode]);
                [payload setJson: "self" value: payload];
                println([payload encode]);
                let array = Json.array();
                [array appendJson: payload];
                [payload setString: "name" value: "again"];
                println([array encode]);
                let parsed = Json.parse("{\"count\":1}");
                let parsedAlias = parsed;
                [parsedAlias setNumber: "count" value: 2];
                println([parsed encode]);
            }
        "#;
        let program = Parser::new(source).unwrap().parse_program().unwrap();
        let mut runtime = Runtime::new(&program);
        runtime.run_main().unwrap();
        let bytecode = compiler_bytecode_for_host(source).unwrap();
        let output = execute_bytecode_for_host(&bytecode).unwrap();
        assert_eq!(runtime.output, output);
        assert_eq!(output, vec![
            r#"{"snapshot":{"n":7,"name":"function"}}"#,
            r#"{"n":7,"name":"after","self":{"n":7,"name":"after"}}"#,
            r#"[{"n":7,"name":"after","self":{"n":7,"name":"after"}}]"#,
            r#"{"count":2}"#,
        ]);
    }

    #[test]
    fn bytecode_vm_rejects_unsupported_instructions() {
        let bytecode = "bytecode ops=1\nentry main\nfn main\nconstruct Widget 0\nend";

        assert_eq!(
            execute_bytecode_for_host(bytecode).unwrap_err(),
            "unknown bytecode class `Widget`"
        );
    }

    #[test]
    fn bytecode_vm_rejects_unbounded_recursion() {
        let bytecode = "bytecode ops=1\nentry main\nfn main\ncall main 0\nend";

        assert!(
            execute_bytecode_for_host(bytecode)
                .unwrap_err()
                .starts_with(&format!(
                    "bytecode call depth exceeded (max {MAX_BYTECODE_CALL_DEPTH})"
                ))
        );
    }

    #[test]
    fn source_and_bytecode_execution_honor_output_budgets() {
        let source = r#"
            fn main() {
                println("x");
                println("y");
            }
        "#;
        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        let mut source_options = RuntimeOptions::default();
        source_options
            .settings
            .insert("runtime.max_output_bytes".to_string(), "1".to_string());
        let mut runtime = Runtime::with_options(&program, source_options);
        assert_eq!(
            runtime.run_main().unwrap_err().message,
            "runtime output budget exceeded (max 1 bytes)"
        );

        let bytecode = "entry main\nfn main\npush_string \"x\"\ncall println 1\npush_string \"y\"\ncall println 1\nend";
        assert_eq!(
            execute_bytecode_for_host_with_settings(
                bytecode,
                HashMap::from([("runtime.max_output_bytes".to_string(), "1".to_string())]),
            )
            .unwrap_err(),
            "runtime output budget exceeded (max 1 bytes)"
        );
    }

    #[test]
    fn source_runtime_honors_configured_execution_limits() {
        let recursive_source = r#"
            fn loop() {
                loop();
            }

            fn main() {
                loop();
            }
        "#;
        let mut parser = Parser::new(recursive_source).unwrap();
        let program = parser.parse_program().unwrap();
        let mut runtime = Runtime::with_options(
            &program,
            RuntimeOptions {
                settings: HashMap::from([("runtime.max_call_depth".to_string(), "3".to_string())]),
                ..RuntimeOptions::default()
            },
        );
        assert!(
            runtime
                .run_main()
                .unwrap_err()
                .message
                .starts_with("runtime call depth exceeded (max 3)")
        );

        let looping_source = r#"
            fn main() {
                while true { }
            }
        "#;
        let mut parser = Parser::new(looping_source).unwrap();
        let program = parser.parse_program().unwrap();
        let mut runtime = Runtime::with_options(
            &program,
            RuntimeOptions {
                settings: HashMap::from([(
                    "runtime.max_instruction_steps".to_string(),
                    "3".to_string(),
                )]),
                ..RuntimeOptions::default()
            },
        );
        assert!(
            runtime
                .run_main()
                .unwrap_err()
                .message
                .starts_with("runtime instruction budget exceeded (max 3)")
        );
    }

    #[test]
    fn source_and_bytecode_execution_honor_deadlines() {
        let source = "fn main() { println(\"ready\"); }";
        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        let mut runtime = Runtime::new(&program);
        runtime.max_execution_duration = Duration::ZERO;
        assert!(
            runtime
                .run_main()
                .unwrap_err()
                .message
                .starts_with("runtime execution deadline exceeded (max 0 ms)")
        );

        let bytecode = "entry main\nfn main\npush_string \"ready\"\ncall println 1\nend";
        let mut vm = BytecodeVm::parse(bytecode, HashMap::new()).unwrap();
        vm.max_execution_duration = Duration::ZERO;
        assert!(
            vm.call("main", Vec::new())
                .unwrap_err()
                .starts_with("bytecode execution deadline exceeded (max 0 ms)")
        );
    }

    #[test]
    fn top_level_executions_reset_runtime_budgets() {
        let source = "fn main() { println(\"ready\"); }";
        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        let mut runtime = Runtime::new(&program);
        runtime.execution_steps = runtime.max_execution_steps;
        runtime.execution_started_at = Instant::now() - Duration::from_secs(60);
        assert!(runtime.run_main().is_ok());

        let bytecode = "entry main\nfn main\npush_string \"ready\"\ncall println 1\nend";
        let mut vm = BytecodeVm::parse(bytecode, HashMap::new()).unwrap();
        vm.instruction_steps = vm.max_instruction_steps;
        vm.execution_started_at = Instant::now() - Duration::from_secs(60);
        assert!(vm.call("main", Vec::new()).is_ok());
    }

    #[test]
    fn bytecode_vm_honors_configured_call_depth() {
        let bytecode = "bytecode ops=1\nentry main\nfn main\ncall main 0\nend";

        assert!(
            execute_bytecode_for_host_with_settings(
                bytecode,
                HashMap::from([("runtime.max_call_depth".to_string(), "3".to_string())]),
            )
            .unwrap_err()
            .starts_with("bytecode call depth exceeded (max 3)")
        );
    }

    #[test]
    fn bytecode_vm_rejects_unbounded_instruction_loops() {
        let bytecode = "bytecode ops=2\nentry main\nfn main\nlabel loop\njump loop\nend";

        assert!(
            execute_bytecode_for_host(bytecode)
                .unwrap_err()
                .starts_with(&format!(
                    "bytecode instruction budget exceeded (max {MAX_BYTECODE_INSTRUCTIONS})"
                ))
        );
    }

    #[test]
    fn bytecode_vm_honors_configured_instruction_budget() {
        let bytecode = "bytecode ops=2\nentry main\nfn main\nlabel loop\njump loop\nend";

        assert!(
            execute_bytecode_for_host_with_settings(
                bytecode,
                HashMap::from([("runtime.max_instruction_steps".to_string(), "3".to_string())]),
            )
            .unwrap_err()
            .starts_with("bytecode instruction budget exceeded (max 3)")
        );
    }

    #[test]
    fn bytecode_vm_applies_string_composition_limit() {
        let value = "a".repeat(MAX_STRING_COMPOSITION_BYTES);
        let bytecode = format!(
            "bytecode ops=4\nentry main\nfn main\npush_string {value:?}\npush_string \"b\"\ncall String.concat 2\nend"
        );

        assert_eq!(
            execute_bytecode_for_host(&bytecode).unwrap_err(),
            format!("String.concat output exceeds {MAX_STRING_COMPOSITION_BYTES} bytes")
        );
    }

    #[test]
    fn bytecode_vm_constructs_classes_and_dispatches_messages() {
        let source = r#"
            class Button {
                var enabled: Bool = true;

                init title: String {
                    self.enabled = true;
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
        "#;

        let bytecode = compiler_bytecode_for_host(source).unwrap();

        assert_eq!(
            execute_bytecode_for_host(&bytecode).unwrap(),
            vec!["clicked"]
        );
    }

    #[test]
    fn bytecode_vm_records_api_routes_and_listener_ports() {
        let bytecode = r#"
entry main
fn health
push_string "{\"ok\":true}"
call Response.json 1
return_value
end
fn main
call Api.new 0
store_local app
push_string "/health"
push_function health
send_local app get:use: 2
pop
push_number 3000
send_local app listen: 1
pop
load_local app
return_value
end
"#;

        let mut vm = BytecodeVm::parse(bytecode, HashMap::new()).unwrap();
        let BytecodeValue::Api(api) = vm.call("main", Vec::new()).unwrap() else {
            panic!("main did not return an API value");
        };
        let route_state = api.borrow();
        assert_eq!(route_state.listening_port, Some(3000));
        assert_eq!(
            route_state.routes,
            vec![BytecodeRoute {
                method: "GET".to_string(),
                path: "/health".to_string(),
                handler: "health".to_string(),
            }]
        );
        drop(route_state);
        assert_eq!(
            vm.invoke_api_route(
                &api,
                BytecodeRequestValue {
                    method: "GET".to_string(),
                    path: "/health".to_string(),
                    ..BytecodeRequestValue::default()
                },
            )
            .unwrap(),
            BytecodeResponseValue {
                status: 200,
                content_type: "application/json".to_string(),
                body: "{\"ok\":true}".to_string(),
                cookies: Vec::new(),
            }
        );
    }

    #[test]
    fn bytecode_vm_passes_request_values_to_api_handlers() {
        let bytecode = r#"
entry main
fn echo
param request
load_local request
send path 0
call Response.json 1
return_value
end
fn main
call Api.new 0
store_local app
push_string "/echo"
push_function echo
send_local app get:use: 2
pop
load_local app
return_value
end
"#;

        let mut vm = BytecodeVm::parse(bytecode, HashMap::new()).unwrap();
        let BytecodeValue::Api(api) = vm.call("main", Vec::new()).unwrap() else {
            panic!("main did not return an API value");
        };

        assert_eq!(
            vm.invoke_api_route(
                &api,
                BytecodeRequestValue {
                    method: "GET".to_string(),
                    path: "/echo".to_string(),
                    body: "ignored".to_string(),
                    headers: HashMap::from([("x-request-id".to_string(), "request-1".to_string())]),
                    ..BytecodeRequestValue::default()
                },
            )
            .unwrap(),
            BytecodeResponseValue {
                status: 200,
                content_type: "application/json".to_string(),
                body: "/echo".to_string(),
                cookies: Vec::new(),
            }
        );
    }

    #[test]
    fn bytecode_vm_normalizes_request_header_names() {
        let bytecode = r#"
entry main
fn readTrace
param request
load_local request
push_string "X-Trace-Id"
send header: 1
call Response.text 1
return_value
end
fn main
call Api.new 0
store_local app
push_string "/trace"
push_function readTrace
send_local app get:use: 2
pop
load_local app
return_value
end
"#;

        let mut vm = BytecodeVm::parse(bytecode, HashMap::new()).unwrap();
        let BytecodeValue::Api(api) = vm.call("main", Vec::new()).unwrap() else {
            panic!("main did not return an API value");
        };
        assert_eq!(
            vm.invoke_api_route(
                &api,
                BytecodeRequestValue {
                    method: "GET".to_string(),
                    path: "/trace".to_string(),
                    headers: HashMap::from([("x-trace-id".to_string(), "trace-123".to_string())]),
                    ..BytecodeRequestValue::default()
                },
            )
            .unwrap(),
            BytecodeResponseValue {
                status: 200,
                content_type: "text/plain; charset=utf-8".to_string(),
                body: "trace-123".to_string(),
                cookies: Vec::new(),
            }
        );
    }

    #[test]
    fn bytecode_vm_records_post_routes() {
        let bytecode = r#"
entry main
fn echo
param request
push_number 201
load_local request
send body 0
call Response.status 2
return_value
end
fn main
call Api.new 0
store_local app
push_string "/echo"
push_function echo
send_local app post:use: 2
pop
load_local app
return_value
end
"#;

        let mut vm = BytecodeVm::parse(bytecode, HashMap::new()).unwrap();
        let BytecodeValue::Api(api) = vm.call("main", Vec::new()).unwrap() else {
            panic!("main did not return an API value");
        };
        assert_eq!(
            vm.invoke_api_route(
                &api,
                BytecodeRequestValue {
                    method: "POST".to_string(),
                    path: "/echo".to_string(),
                    body: "payload".to_string(),
                    ..BytecodeRequestValue::default()
                },
            )
            .unwrap(),
            BytecodeResponseValue {
                status: 201,
                content_type: "application/json".to_string(),
                body: "payload".to_string(),
                cookies: Vec::new(),
            }
        );
    }

    #[test]
    fn bytecode_vm_rejects_unsafe_redirect_targets() {
        let bytecode = r#"
entry main
fn main
push_string "https://example.invalid/redirect"
call Response.redirect 1
return_value
end
"#;

        let mut vm = BytecodeVm::parse(bytecode, HashMap::new()).unwrap();
        assert!(
            vm.call("main", Vec::new())
                .unwrap_err()
                .contains("redirect target must be a local absolute path without line breaks")
        );
    }

    #[test]
    fn bytecode_vm_rejects_unsafe_cookie_values() {
        let bytecode = r#"
entry main
fn main
push_string "ok"
call Response.text 1
push_string "session"
push_string "signed\r\ninjected=true"
send withCookie:value: 2
return_value
end
"#;

        let mut vm = BytecodeVm::parse(bytecode, HashMap::new()).unwrap();
        assert!(
            vm.call("main", Vec::new())
                .unwrap_err()
                .contains("cookie value must contain only letters, numbers, `.`, `_`, or `-`")
        );
    }

    #[test]
    fn bytecode_vm_registers_and_invokes_local_tools() {
        let bytecode = r#"
            entry main
            fn uppercase
            param input
            push_string "OBJECTIVE OXIDE"
            return_value
            end
            fn main
            push_string "uppercase"
            push_function uppercase
            call Tool.register 2
            store_local tool
            load_local tool
            send name 0
            call println 1
            load_local tool
            push_string "objective oxide"
            send invoke: 1
            call println 1
            call Tool.available 0
            call println 1
            push_string "uppercase"
            call Tool.named 1
            push_string "again"
            send invoke: 1
            call println 1
            end
        "#;

        let bytecode = bytecode
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .collect::<Vec<_>>()
            .join("\n");

        assert_eq!(
            execute_bytecode_for_host(&bytecode).unwrap(),
            vec![
                "uppercase",
                "OBJECTIVE OXIDE",
                "uppercase",
                "OBJECTIVE OXIDE"
            ]
        );
    }

    #[test]
    fn bytecode_vm_rejects_unknown_function_references() {
        let bytecode = "entry main\nfn main\npush_function missing\nend";

        assert_eq!(
            execute_bytecode_for_host(bytecode).unwrap_err(),
            "unknown bytecode function `missing`"
        );
    }

    #[test]
    fn bytecode_vm_stack_failures_identify_the_function_and_instruction() {
        let bytecode = "entry main\nfn main\ncall println 1\nend";

        assert_eq!(
            execute_bytecode_for_host(bytecode).unwrap_err(),
            "bytecode stack underflow at `call println 1` in `main` at instruction 0"
        );
    }

    #[test]
    fn bytecode_vm_executes_pure_string_and_number_intrinsics() {
        let bytecode = r#"
bytecode ops=20
entry main
fn main
push_string "cart-"
push_string "buyer"
call String.concat 2
call println 1
pop
push_string "42"
call Number.parse 1
call println 1
pop
push_string "not-a-number"
push_number 7
call Number.parseOr 2
call println 1
pop
push_number 1
call Number.isPositive 1
call println 1
pop
end
"#;

        assert_eq!(
            execute_bytecode_for_host(bytecode).unwrap(),
            vec!["cart-buyer", "42", "7", "true"]
        );
    }

    #[test]
    fn bytecode_vm_returns_main_string_for_compiler_artifacts() {
        let bytecode = "entry main\nfn main\npush_string \"compiled\"\nreturn_value\nend";

        assert_eq!(
            execute_bytecode_main_string_for_host_with_settings_and_call_depth(
                bytecode,
                HashMap::new(),
                256,
            )
            .unwrap(),
            "compiled"
        );

        let non_string = "entry main\nfn main\npush_number 1\nreturn_value\nend";
        assert_eq!(
            execute_bytecode_main_string_for_host_with_settings_and_call_depth(
                non_string,
                HashMap::new(),
                256,
            )
            .unwrap_err(),
            "bytecode main returned 1 instead of String"
        );
    }

    #[test]
    fn bytecode_vm_builds_parses_and_reads_json_values() {
        let source = r#"
            fn main() {
                let payload = Json.object();
                [payload setString: "name" value: "oxide"];
                [payload setNumber: "count" value: 2];
                let tags = Json.array();
                [tags appendString: "fast"];
                [payload setJson: "tags" value: tags];
                println([payload string: "name"]);
                println([payload number: "count"]);
                println([payload array: "tags"]);
                println([payload encode]);

                let parsed = Json.parse("{\"ready\":true}");
                println([parsed bool: "ready"]);
            }
        "#;

        let bytecode = compiler_bytecode_for_host(source).unwrap();

        assert_eq!(
            execute_bytecode_for_host(&bytecode).unwrap(),
            vec![
                "oxide",
                "2",
                r#"["fast"]"#,
                r#"{"count":2,"name":"oxide","tags":["fast"]}"#,
                "true"
            ]
        );
    }

    #[test]
    fn bytecode_vm_preserves_class_dispatch_for_json_named_selectors() {
        let source = r#"
            class Recorder {
                init name: String {}

                msg setString key: String value: String {
                    println(key);
                    println(value);
                }
            }

            fn main() {
                let recorder = Recorder name: "events";
                [recorder setString: "class" value: "dispatch"];
            }
        "#;

        let bytecode = compiler_bytecode_for_host(source).unwrap();

        assert_eq!(
            execute_bytecode_for_host(&bytecode).unwrap(),
            vec!["class", "dispatch"]
        );
    }

    #[test]
    fn compiler_rejects_try_without_a_compatible_result_return() {
        let source = r#"
            fn invalid() -> String {
                let title = try Result.ok("ready");
                return title;
            }

            fn main() {}
        "#;

        assert_eq!(
            compiler_typecheck_for_host(source).unwrap_err(),
            "type mismatch: expected `String`, got `Result<Never, Never>`"
        );
    }

    #[test]
    fn compiler_rejects_plain_value_for_result_return() {
        let source = r#"
            fn load() -> Result<String, IOError> {
                return "loaded";
            }

            fn main() {}
        "#;

        assert_eq!(
            compiler_typecheck_for_host(source).unwrap_err(),
            "type mismatch: expected `Result<String, IOError>`, got `String`"
        );
    }

    #[test]
    fn compiler_rejects_result_with_wrong_arity() {
        let source = r#"
            fn load() -> Result<String> {
                return Result.ok("loaded");
            }

            fn main() {}
        "#;

        assert_eq!(
            compiler_typecheck_for_host(source).unwrap_err(),
            "`Result` expects 2 type arguments, got 1"
        );
    }

    #[test]
    fn compiler_rejects_type_arguments_on_non_generic_type() {
        let source = r#"
            fn main(value: String<IOError>) {}
        "#;

        assert_eq!(
            compiler_typecheck_for_host(source).unwrap_err(),
            "`String` does not accept type arguments"
        );
    }

    #[test]
    fn compiler_typechecks_typed_job_result_flow() {
        let source = r#"
            fn notify(job: Job<String>) {
                let result = [job result];
                println(result);
            }

            fn main() {
                let job = Job.start("image-generation");
                [job finish: "done"];
                notify(job);
            }
        "#;

        assert_eq!(
            compiler_typecheck_for_host(source).unwrap(),
            "type-ok functions=2 classes=0 protocols=0"
        );
    }

    #[test]
    fn compiler_typechecks_job_registry_list_calls() {
        let source = r#"
            fn main() {
                println(Job.list());
                println(Job.summary());
                println(Job.listStatus("running"));
            }
        "#;

        assert_eq!(
            compiler_typecheck_for_host(source).unwrap(),
            "type-ok functions=1 classes=0 protocols=0"
        );
    }

    #[test]
    fn compiler_typechecks_peer_registry_calls() {
        let source = r#"
            fn main() {
                println(Service.peers());
                println(Service.registry());
                println(Service.check("vision"));
                let routed = Service.route("first");
                println([routed name]);
                let peer = Service.discover("vision");
                println([peer address]);
            }
        "#;

        assert_eq!(
            compiler_typecheck_for_host(source).unwrap(),
            "type-ok functions=1 classes=0 protocols=0"
        );
    }

    #[test]
    fn compiler_rejects_job_callback_with_wrong_job_type() {
        let source = r#"
            fn notify(job: Job<Number>) {
                println([job status]);
            }

            fn main() {
                let job = Job.start("image-generation");
                [job onComplete: notify];
            }
        "#;

        assert_eq!(
            compiler_typecheck_for_host(source).unwrap_err(),
            "`notify` must accept `Job<String>` for `Job.onComplete:`, got `Job<Number>`"
        );
    }

    #[test]
    fn compiler_rejects_job_callback_with_wrong_arity() {
        let source = r#"
            fn notify() {
                println("done");
            }

            fn main() {
                let job = Job.start("image-generation");
                [job onComplete: notify];
            }
        "#;

        assert_eq!(
            compiler_typecheck_for_host(source).unwrap_err(),
            "`notify` must accept 1 argument for `Job.onComplete:`, got 0"
        );
    }

    #[test]
    fn compiler_rejects_job_callback_with_return_value() {
        let source = r#"
            fn notify(job: Job<String>) -> String {
                return [job result];
            }

            fn main() {
                let job = Job.start("image-generation");
                [job onComplete: notify];
            }
        "#;

        assert_eq!(
            compiler_typecheck_for_host(source).unwrap_err(),
            "`notify` must return `Unit` for `Job.onComplete:`, got `String`"
        );
    }

    #[test]
    fn compiler_rejects_job_callback_expression_handler() {
        let source = r#"
            fn main() {
                let job = Job.start("image-generation");
                [job onComplete: "notify"];
            }
        "#;

        assert_eq!(
            compiler_typecheck_for_host(source).unwrap_err(),
            "`Job.onComplete:` requires a function handler"
        );
    }

    #[test]
    fn compiler_rejects_untyped_job() {
        let source = r#"
            fn notify(job: Job) {
                println([job status]);
            }

            fn main() {}
        "#;

        assert_eq!(
            compiler_typecheck_for_host(source).unwrap_err(),
            "`Job` expects 1 type arguments, got 0"
        );
    }

    #[test]
    fn compiler_rejects_non_transferable_job_results() {
        let source = r#"
            class Cart {
                var total: Number;
            }

            fn notify(job: Job<Cart>) {}
        "#;

        assert_eq!(
            compiler_typecheck_for_host(source).unwrap_err(),
            "`Job` result type `Cart` is not safe to transfer across an async boundary"
        );
    }

    #[test]
    fn compiler_accepts_nested_transferable_job_results() {
        let source = r#"
            fn notify(job: Job<Result<Json, String>>) {}
        "#;

        assert_eq!(
            compiler_typecheck_for_host(source).unwrap(),
            "type-ok functions=1 classes=0 protocols=0"
        );
    }

    #[test]
    fn compiler_rejects_wrong_job_finish_type() {
        let source = r#"
            fn main() {
                let job = Job.start("image-generation");
                [job finish: 42];
            }
        "#;

        assert_eq!(
            compiler_typecheck_for_host(source).unwrap_err(),
            "type mismatch: expected `String`, got `Number`"
        );
    }

    #[test]
    fn compiler_rejects_unknown_field_type() {
        let source = r#"
            class Box {
                var value: MissingType;
            }

            fn main() {}
        "#;

        assert_eq!(
            compiler_typecheck_for_host(source).unwrap_err(),
            "unknown type `MissingType`"
        );
    }

    #[test]
    fn compiler_rejects_unknown_protocol_conformance() {
        let source = r#"
            class Worker: MissingProtocol {
            }

            fn main() {}
        "#;

        assert_eq!(
            compiler_typecheck_for_host(source).unwrap_err(),
            "class `Worker` conforms to unknown protocol `MissingProtocol`"
        );
    }

    #[test]
    fn compiler_rejects_missing_protocol_requirement() {
        let source = r#"
            protocol Runnable {
                msg run;
            }

            class Worker: Runnable {
            }

            fn main() {}
        "#;

        assert_eq!(
            compiler_typecheck_for_host(source).unwrap_err(),
            "class `Worker` does not implement protocol `Runnable` requirement `run`"
        );
    }

    #[test]
    fn compiler_rejects_protocol_message_parameter_type_mismatch() {
        let source = r#"
            protocol UploadProgressDelegate {
                msg uploadProgress sent: Number total: Number;
            }

            class Logger: UploadProgressDelegate {
                msg uploadProgress sent: String total: Number {
                }
            }

            fn main() {}
        "#;

        assert_eq!(
            compiler_typecheck_for_host(source).unwrap_err(),
            "class `Logger` message `uploadProgress:total:` does not match protocol `UploadProgressDelegate` requirement signature"
        );
    }

    #[test]
    fn compiler_accepts_matching_protocol_message_parameter_types() {
        let source = r#"
            protocol UploadProgressDelegate {
                msg uploadProgress sent: Number total: Number;
            }

            class Logger: UploadProgressDelegate {
                msg uploadProgress sent: Number total: Number {
                }
            }

            fn main() {}
        "#;

        assert_eq!(
            compiler_typecheck_for_host(source).unwrap(),
            "type-ok functions=1 classes=1 protocols=1"
        );
    }

    #[test]
    fn compiler_rejects_unknown_function_call() {
        let source = r#"
            fn main() {
                missing();
            }
        "#;

        assert_eq!(
            compiler_typecheck_for_host(source).unwrap_err(),
            "unknown function `missing`"
        );
    }

    #[test]
    fn compiler_rejects_unknown_message_send() {
        let source = r#"
            class Button {
                init title: String {
                }

                msg click {
                    println("clicked");
                }
            }

            fn main() {
                let button = Button title: "Save";
                [button missing];
            }
        "#;

        assert_eq!(
            compiler_typecheck_for_host(source).unwrap_err(),
            "`Button` does not understand message `missing`"
        );
    }

    #[test]
    fn compiler_rejects_return_type_mismatch() {
        let source = r#"
            fn label() -> String {
                return 42;
            }

            fn main() {}
        "#;

        assert_eq!(
            compiler_typecheck_for_host(source).unwrap_err(),
            "type mismatch: expected `String`, got `Number`"
        );
    }

    #[test]
    fn compiler_rejects_unknown_field_access() {
        let source = r#"
            class Button {
                var title: String;

                init title: String {
                    self.title = title;
                }
            }

            fn main() {
                let button = Button title: "Save";
                println(button.missing);
            }
        "#;

        assert_eq!(
            compiler_typecheck_for_host(source).unwrap_err(),
            "unknown field `missing` on `Button`"
        );
    }

    #[test]
    fn compiler_typechecks_linked_sources() {
        let shared = r#"
            protocol Renderable {
                msg render;
            }

            class SharedButton: Renderable {
                var title: String;

                init title: String {
                    self.title = title;
                }

                msg render {
                    println(self.title);
                }
            }

            fn makeTitle() -> String {
                return "Shared";
            }
        "#;
        let main = r#"
            fn main() {
                let button = SharedButton title: makeTitle();
                [button render];
            }
        "#;

        assert_eq!(
            compiler_typecheck_sources_for_host(&[("shared.oox", shared), ("main.oox", main)])
                .unwrap(),
            "type-ok functions=2 classes=1 protocols=1"
        );
    }

    #[test]
    fn compiler_typechecks_linked_library_sources_without_entrypoint_collisions() {
        let core = r#"
            protocol Renderable {
                msg render;
            }

            fn main() {
                println("core");
            }
        "#;
        let widgets = r#"
            class SharedButton: Renderable {
                msg render {
                    println("rendered");
                }
            }

            fn main() {
                let button = SharedButton;
                [button render];
            }
        "#;

        assert_eq!(
            compiler_typecheck_library_sources_for_host(&[
                ("core.oox", core),
                ("widgets.oox", widgets),
            ])
            .unwrap(),
            "type-ok functions=0 classes=1 protocols=1"
        );
    }

    #[test]
    fn compiler_typechecks_import_graph_with_library_entrypoint_removed() {
        let library = r#"
            fn sharedTitle() -> String {
                return "library";
            }

            fn main() {
                println("library");
            }
        "#;
        let app = r#"
            import "library.oox";

            fn main() {
                let title = sharedTitle();
                println(title);
            }
        "#;

        assert_eq!(
            compiler_typecheck_import_graph_for_host(
                &[("library.oox", library), ("app.oox", app)],
                "app.oox",
            )
            .unwrap(),
            "type-ok functions=2 classes=0 protocols=0"
        );
    }

    #[test]
    fn compiler_rejects_unlinked_source_symbol() {
        let main = r#"
            fn main() {
                let button = SharedButton title: "Shared";
                [button render];
            }
        "#;

        assert_eq!(
            compiler_typecheck_sources_for_host(&[("main.oox", main)]).unwrap_err(),
            "unknown constructor `SharedButton`"
        );
    }

    #[test]
    fn compiler_rejects_function_argument_type_mismatch() {
        let source = r#"
            fn greet(name: String) {
                println(name);
            }

            fn main() {
                greet(42);
            }
        "#;

        assert_eq!(
            compiler_typecheck_for_host(source).unwrap_err(),
            "type mismatch: expected `String`, got `Number`"
        );
    }

    #[test]
    fn compiler_rejects_constructor_argument_type_mismatch() {
        let source = r#"
            class Button {
                var title: String;

                init title: String {
                    self.title = title;
                }
            }

            fn main() {
                let button = Button title: 42;
            }
        "#;

        assert_eq!(
            compiler_typecheck_for_host(source).unwrap_err(),
            "type mismatch: expected `String`, got `Number`"
        );
    }

    #[test]
    fn compiler_rejects_message_argument_type_mismatch() {
        let source = r#"
            class Button {
                var title: String;

                init title: String {
                    self.title = title;
                }

                msg setTitle title: String {
                    self.title = title;
                }
            }

            fn main() {
                let button = Button title: "Save";
                [button setTitle: 42];
            }
        "#;

        assert_eq!(
            compiler_typecheck_for_host(source).unwrap_err(),
            "type mismatch: expected `String`, got `Number`"
        );
    }

    #[test]
    fn compiler_rejects_move_after_use() {
        let source = r#"
            fn consume(value: String) {
                println(value);
            }

            fn main() {
                let title = "Inbox";
                consume(title);
                consume(title);
            }
        "#;

        assert_eq!(
            compiler_typecheck_for_host(source).unwrap_err(),
            "use of moved value `title`"
        );
    }

    #[test]
    fn compiler_allows_immutable_borrow_without_move() {
        let source = r#"
            fn inspect(value: &String) {
                println(value);
            }

            fn consume(value: String) {
                println(value);
            }

            fn main() {
                let title = "Inbox";
                inspect(title);
                consume(title);
            }
        "#;

        assert_eq!(
            compiler_typecheck_for_host(source).unwrap(),
            "type-ok functions=3 classes=0 protocols=0"
        );
    }

    #[test]
    fn compiler_rejects_returning_a_borrowed_parameter() {
        let source = r#"
            fn escape(value: &String) -> String {
                return value;
            }

            fn main() {}
        "#;

        assert_eq!(
            compiler_typecheck_for_host(source).unwrap_err(),
            "cannot return borrowed value `value`"
        );
    }

    #[test]
    fn compiler_rejects_passing_a_borrowed_parameter_to_an_owner() {
        let source = r#"
            fn consume(value: String) {}

            fn forward(value: &String) {
                consume(value);
            }

            fn main() {}
        "#;

        assert_eq!(
            compiler_typecheck_for_host(source).unwrap_err(),
            "cannot pass borrowed value `value` to an owning parameter"
        );
    }

    #[test]
    fn compiler_rejects_storing_a_borrowed_parameter_in_a_field() {
        let source = r#"
            class Label {
                var text: String;

                init text: &String {
                    self.text = text;
                }
            }

            fn main() {}
        "#;

        assert_eq!(
            compiler_typecheck_for_host(source).unwrap_err(),
            "cannot store borrowed value `text` in a field"
        );
    }

    #[test]
    fn compiler_rejects_a_borrow_that_escapes_through_a_conditional_assignment() {
        let source = r#"
            fn escape(chooseBorrow: Bool, borrowed: &String) -> String {
                let value = "owned";
                if chooseBorrow {
                    value = borrowed;
                }
                return value;
            }

            fn main() {}
        "#;

        assert_eq!(
            compiler_typecheck_for_host(source).unwrap_err(),
            "cannot return borrowed value `value`"
        );
    }

    #[test]
    fn compiler_rejects_mutable_borrow_conflict() {
        let source = r#"
            fn update(read: &String, write: &mut String) {
                println(read);
                println(write);
            }

            fn main() {
                let title = "Inbox";
                update(title, title);
            }
        "#;

        assert_eq!(
            compiler_typecheck_for_host(source).unwrap_err(),
            "cannot mutably borrow `title` while another borrow is active"
        );
    }

    #[test]
    fn compiler_rejects_let_assignment_move_after_use() {
        let source = r#"
            fn main() {
                let title = "Inbox";
                let copied = title;
                println(title);
                println(copied);
            }
        "#;

        assert_eq!(
            compiler_typecheck_for_host(source).unwrap_err(),
            "use of moved value `title`"
        );
    }

    #[test]
    fn compiler_rejects_field_assignment_move_after_use() {
        let source = r#"
            class Button {
                var title: String;

                init title: String {
                    self.title = title;
                    println(title);
                }
            }

            fn main() {}
        "#;

        assert_eq!(
            compiler_typecheck_for_host(source).unwrap_err(),
            "use of moved value `title`"
        );
    }

    #[test]
    fn compiler_rejects_return_move_after_use() {
        let source = r#"
            fn pick() -> String {
                let title = "Inbox";
                return title;
                println(title);
            }

            fn main() {}
        "#;

        assert_eq!(
            compiler_typecheck_for_host(source).unwrap_err(),
            "use of moved value `title`"
        );
    }

    #[test]
    fn compiler_rejects_value_used_after_a_conditional_move() {
        let source = r#"
            fn process(accepted: Bool) {
                let title = "Inbox";
                if accepted {
                    let archived = title;
                    println(archived);
                } else {
                    println("rejected");
                }
                println(title);
            }
        "#;

        assert_eq!(
            compiler_typecheck_for_host(source).unwrap_err(),
            "use of moved value `title`"
        );
    }

    #[test]
    fn runs_else_branch_and_emits_distinct_branch_labels() {
        let source = r#"
            fn choose(accepted: Bool) -> String {
                if accepted {
                    return "accepted";
                } else {
                    return "rejected";
                }
            }

            fn main() {
                println(choose(false));
            }
        "#;
        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        let mut runtime = Runtime::new(&program);

        assert_eq!(runtime.run_main().unwrap(), Value::Unit);
        assert_eq!(runtime.take_output(), vec!["rejected".to_string()]);
        let bytecode = compiler_bytecode_for_host(source).unwrap();
        assert!(bytecode.contains("jump_if_false else_if_0"));
        assert!(bytecode.contains("label else_if_0"));
        assert!(bytecode.contains("label end_if_0"));
    }

    #[test]
    fn parses_typed_json_fields_for_verified_webhook_handlers() {
        let source = r#"
            fn main() {
                let raw = "{\"eventId\":\"evt-7\",\"amount\":2500,\"paid\":true}";
                let event = Json.parse(raw);
                println([event string: "eventId"]);
                println([event number: "amount"]);
                println([event bool: "paid"]);
                println(raw);
            }
        "#;
        assert_eq!(
            compiler_typecheck_for_host(source).unwrap(),
            "type-ok functions=1 classes=0 protocols=0"
        );
        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        let mut runtime = Runtime::new(&program);

        assert_eq!(runtime.run_main().unwrap(), Value::Unit);
        assert_eq!(
            runtime.take_output(),
            vec![
                "evt-7".to_string(),
                "2500".to_string(),
                "true".to_string(),
                "{\"eventId\":\"evt-7\",\"amount\":2500,\"paid\":true}".to_string(),
            ]
        );
    }

    #[test]
    fn clock_and_identifier_apis_are_typed_and_generate_safe_values() {
        let source = r#"
            fn main() {
                println(Clock.now());
                println(Id.new());
                println(Id.new());
            }
        "#;
        assert_eq!(
            compiler_typecheck_for_host(source).unwrap(),
            "type-ok functions=1 classes=0 protocols=0"
        );
        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        let mut runtime = Runtime::new(&program);

        assert_eq!(runtime.run_main().unwrap(), Value::Unit);
        let output = runtime.take_output();
        assert!(output[0].parse::<i64>().is_ok());
        assert_eq!(output[1].len(), 32);
        assert_eq!(output[2].len(), 32);
        assert!(output[1].bytes().all(|byte| byte.is_ascii_hexdigit()));
        assert!(output[2].bytes().all(|byte| byte.is_ascii_hexdigit()));
        assert_ne!(output[1], output[2]);
    }

    #[test]
    fn json_arrays_encode_bound_database_parameters_without_string_assembly() {
        let source = r#"
            fn main() {
                let parameters = Json.array();
                [parameters appendString: "order-\"quoted\""];
                [parameters appendNumber: 2599];
                println([parameters encode]);
            }
        "#;
        assert_eq!(
            compiler_typecheck_for_host(source).unwrap(),
            "type-ok functions=1 classes=0 protocols=0"
        );
        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        let mut runtime = Runtime::new(&program);

        assert_eq!(runtime.run_main().unwrap(), Value::Unit);
        assert_eq!(
            runtime.take_output(),
            vec![r#"["order-\"quoted\"",2599]"#.to_string()]
        );
    }

    #[test]
    fn json_builders_construct_nested_bound_transaction_payloads() {
        let source = r#"
            fn main() {
                let parameters = Json.array();
                [parameters appendString: "cart-1"];
                [parameters appendNumber: 2];
                let statement = Json.object();
                [statement setString: "sql" value: "INSERT INTO items (cart_id, quantity) VALUES (?1, ?2)"];
                [statement setJson: "parameters" value: parameters];
                let statements = Json.array();
                [statements appendJson: statement];
                println([statements encode]);
            }
        "#;
        assert_eq!(
            compiler_typecheck_for_host(source).unwrap(),
            "type-ok functions=1 classes=0 protocols=0"
        );
        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        let mut runtime = Runtime::new(&program);

        assert_eq!(runtime.run_main().unwrap(), Value::Unit);
        assert_eq!(
            runtime.take_output(),
            vec![r#"[{"parameters":["cart-1",2],"sql":"INSERT INTO items (cart_id, quantity) VALUES (?1, ?2)"}]"#.to_string()]
        );
    }

    #[test]
    fn builds_escaped_json_without_consuming_source_values() {
        let source = r#"
            fn main() {
                let orderId = "order-\"quoted\"";
                let payload = Json.object();
                [payload setString: "orderId" value: orderId];
                [payload setNumber: "quantity" value: 2];
                [payload setBool: "expedited" value: true];
                let encoded = [payload encode];
                let parsed = Json.parse(encoded);
                println([parsed string: "orderId"]);
                println([parsed number: "quantity"]);
                println([parsed bool: "expedited"]);
                println(orderId);
            }
        "#;
        assert!(compiler_typecheck_for_host(source).is_ok());
        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        let mut runtime = Runtime::new(&program);

        assert_eq!(runtime.run_main().unwrap(), Value::Unit);
        assert_eq!(
            runtime.take_output(),
            vec![
                "order-\"quoted\"".to_string(),
                "2".to_string(),
                "true".to_string(),
                "order-\"quoted\"".to_string(),
            ]
        );
        assert!(
            bounded_json_encode(&JsonValue::String("a".repeat(MAX_STRING_COMPOSITION_BYTES)))
                .is_err()
        );
    }

    #[test]
    fn creates_explicit_non_success_json_responses() {
        let source = r#"
            fn reject() -> Response {
                return Response.status(401, "{\"ok\":false}");
            }

            fn main() {}
        "#;
        assert!(compiler_typecheck_for_host(source).is_ok());
        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        let mut runtime = Runtime::new(&program);

        let response = runtime.call_function("reject", Vec::new()).unwrap();
        assert!(matches!(
            response,
            Value::Response(ResponseValue {
                status: 401,
                content_type,
                ..
            }) if content_type == "application/json"
        ));
    }

    #[test]
    fn parses_numeric_request_metadata_without_consuming_the_header_value() {
        let source = r#"
            fn main() {
                let timestampHeader = "1000000";
                let timestamp = Number.parse(timestampHeader);
                println(timestamp);
                println(timestampHeader);
            }
        "#;
        assert!(compiler_typecheck_for_host(source).is_ok());
        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        let mut runtime = Runtime::new(&program);

        assert_eq!(runtime.run_main().unwrap(), Value::Unit);
        assert_eq!(
            runtime.take_output(),
            vec!["1000000".to_string(), "1000000".to_string()]
        );
    }

    #[test]
    fn composes_bounded_strings_without_consuming_inputs() {
        let source = r#"
            fn main() {
                let prefix = "{\"order\":\"";
                let id = "order-42";
                let payload = String.concat(String.concat(prefix, id), "\"}");
                println(payload);
                println(prefix);
                println(id);
            }
        "#;
        assert!(compiler_typecheck_for_host(source).is_ok());
        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        let mut runtime = Runtime::new(&program);

        assert_eq!(runtime.run_main().unwrap(), Value::Unit);
        assert_eq!(
            runtime.take_output(),
            vec![
                "{\"order\":\"order-42\"}".to_string(),
                "{\"order\":\"".to_string(),
                "order-42".to_string(),
            ]
        );
        assert!(bounded_string_concat(&"a".repeat(MAX_STRING_COMPOSITION_BYTES), "b").is_err());
    }

    #[test]
    fn compiler_allows_copy_number_after_assignment() {
        let source = r#"
            fn main() {
                let count = 1;
                let again = count;
                println(count);
                println(again);
            }
        "#;

        assert_eq!(
            compiler_typecheck_for_host(source).unwrap(),
            "type-ok functions=1 classes=0 protocols=0"
        );
    }

    #[test]
    fn runs_message_send_mutation() {
        let source = include_str!("../../../examples/messaging.oox");
        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        let mut runtime = Runtime::new(&program);

        assert_eq!(runtime.run_main().unwrap(), Value::Unit);
        assert_eq!(runtime.take_output(), vec!["clicked".to_string()]);
    }

    #[test]
    fn persisted_jobs_reload_across_runtime_instances() {
        let _guard = job_store_test_lock();
        let _ = fs::remove_file(job_store_path(91));
        let source = r#"
            fn main() {}
        "#;
        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        let mut runtime = Runtime::new(&program);
        let job = JobValue {
            id: 91,
            name: "persisted".to_string(),
            status: JobStatus::Complete,
            progress: 100,
            stage: "finished".to_string(),
            result: Some("done".to_string()),
            on_complete: None,
            created_at: 1000,
            updated_at: 1000,
        };
        runtime.persist_job(&job).unwrap();

        let mut fresh = Runtime::new(&program);
        assert_eq!(fresh.job_by_id(91).unwrap(), job);
        assert_eq!(JobStatus::Complete, fresh.jobs.get(&91).unwrap().status);
        assert!(fresh.next_job_id > 91);
        let _ = fs::remove_file(job_store_path(91));
    }

    #[test]
    fn image_progress_files_report_executor_stage() {
        let _guard = job_store_test_lock();
        let path = image_progress_path(1501).unwrap();
        let _ = fs::remove_file(&path);
        fs::write(&path, r#"{"progress":72,"stage":"denoising"}"#).unwrap();

        let progress = load_image_progress(&path).unwrap();

        assert_eq!(progress, Some((72, "denoising".to_string())));
        let _ = fs::remove_file(path);
    }

    #[test]
    fn executor_progress_streams_parse_bounded_stage_updates() {
        assert_eq!(
            executor_progress_update(r#"{"progress":72,"stage":"denoising"}"#),
            Some((72, "denoising".to_string()))
        );
        assert_eq!(
            executor_progress_update(r#"{"progress":125,"stage":"saving"}"#),
            Some((100, "saving".to_string()))
        );
        assert!(executor_progress_update(r#"{"progress":20}"#).is_none());
        assert!(executor_progress_update("not-json").is_none());
    }

    #[test]
    fn image_job_timeout_uses_profile_setting() {
        let mut parser = Parser::new("fn main() {}").unwrap();
        let program = parser.parse_program().unwrap();
        let mut options = RuntimeOptions::default();
        options
            .settings
            .insert("jobs.image_timeout_ms".to_string(), "12345".to_string());
        let runtime = Runtime::with_options(&program, options);

        assert_eq!(runtime.image_job_timeout_ms(), 12_345);
    }

    #[test]
    fn canceled_jobs_are_not_overwritten_by_worker_completion() {
        let _guard = job_store_test_lock();
        let id = 1_701;
        let _ = fs::remove_file(job_store_path(id));
        let canceled = JobValue {
            id,
            name: "image-generation".to_string(),
            status: JobStatus::Canceled,
            progress: 25,
            stage: "canceled".to_string(),
            result: None,
            on_complete: None,
            created_at: 1_000,
            updated_at: 2_000,
        };
        save_job(&canceled).unwrap();

        let running = JobValue {
            status: JobStatus::Running,
            stage: "generating".to_string(),
            ..canceled.clone()
        };
        finish_worker_job(running, Ok("generated-image".to_string()));

        assert_eq!(load_job(id).unwrap().unwrap(), canceled);
        let _ = fs::remove_file(job_store_path(id));
    }

    #[test]
    fn canceled_pending_jobs_cannot_be_claimed_by_workers() {
        let _guard = job_store_test_lock();
        let id = 1_703;
        let _ = fs::remove_file(job_store_path(id));
        let pending = JobValue {
            id,
            name: "text-completion".to_string(),
            status: JobStatus::Pending,
            progress: 0,
            stage: "queued".to_string(),
            result: None,
            on_complete: None,
            created_at: 1_000,
            updated_at: 1_000,
        };
        save_job(&pending).unwrap();

        let canceled = cancel_persisted_job(id).unwrap();
        assert_eq!(canceled.status, JobStatus::Canceled);
        assert!(
            claim_worker_job(pending, 10, "contacting provider")
                .unwrap()
                .is_none()
        );
        assert_eq!(load_job(id).unwrap().unwrap(), canceled);
        let _ = fs::remove_file(job_store_path(id));
    }

    #[test]
    fn terminal_jobs_cannot_be_canceled_twice() {
        let _guard = job_store_test_lock();
        let source = r#"
            fn main() {
                let job = Job.start("cleanup");
                let id = [job id];
                Job.cancel(id);
                Job.cancel(id);
            }
        "#;
        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        let mut runtime = Runtime::new(&program);
        runtime.next_job_id = 1_702;
        let _ = fs::remove_file(job_store_path(1_702));

        let error = runtime.run_main().unwrap_err();

        assert!(error.message.contains("cannot cancel terminal job"));
        let _ = fs::remove_file(job_store_path(1_702));
    }

    #[test]
    fn cleanup_removes_old_terminal_jobs() {
        let _guard = job_store_test_lock();
        let _ = fs::remove_file(job_store_path(1601));
        let mut parser = Parser::new("fn main() {}").unwrap();
        let program = parser.parse_program().unwrap();
        let mut options = RuntimeOptions::default();
        options
            .settings
            .insert("jobs.retention_ms".to_string(), "1".to_string());
        let mut runtime = Runtime::with_options(&program, options);
        runtime
            .persist_job(&JobValue {
                id: 1601,
                name: "old-job".to_string(),
                status: JobStatus::Complete,
                progress: 100,
                stage: "finished".to_string(),
                result: Some("done".to_string()),
                on_complete: None,
                created_at: 1000,
                updated_at: 1000,
            })
            .unwrap();
        thread::sleep(Duration::from_millis(5));

        assert!(runtime.cleanup_job_registry().unwrap() >= 1);
        assert!(!job_store_path(1601).exists());
    }

    #[test]
    fn cleanup_keeps_recent_terminal_jobs_by_updated_time() {
        let _guard = job_store_test_lock();
        let _ = fs::remove_file(job_store_path(1603));
        let mut parser = Parser::new("fn main() {}").unwrap();
        let program = parser.parse_program().unwrap();
        let mut options = RuntimeOptions::default();
        options
            .settings
            .insert("jobs.retention_ms".to_string(), "60000".to_string());
        let mut runtime = Runtime::with_options(&program, options);
        let now = now_epoch_ms();
        runtime
            .persist_job(&JobValue {
                id: 1603,
                name: "recent-job".to_string(),
                status: JobStatus::Complete,
                progress: 100,
                stage: "finished".to_string(),
                result: Some("done".to_string()),
                on_complete: None,
                created_at: now,
                updated_at: now,
            })
            .unwrap();

        let _ = runtime.cleanup_job_registry().unwrap();

        assert!(job_store_path(1603).exists());
        let _ = fs::remove_file(job_store_path(1603));
    }

    #[test]
    fn cleanup_removes_progress_for_terminal_or_missing_jobs() {
        let _guard = job_store_test_lock();
        let _ = fs::remove_file(job_store_path(1602));
        let _ = fs::remove_file(image_progress_path(1602).unwrap());
        let mut parser = Parser::new("fn main() {}").unwrap();
        let program = parser.parse_program().unwrap();
        let mut runtime = Runtime::new(&program);
        runtime
            .persist_job(&JobValue {
                id: 1602,
                name: "finished-job".to_string(),
                status: JobStatus::Failed,
                progress: 100,
                stage: "finished".to_string(),
                result: Some("failed".to_string()),
                on_complete: None,
                created_at: 1000,
                updated_at: 1000,
            })
            .unwrap();
        let progress_path = image_progress_path(1602).unwrap();
        fs::write(&progress_path, r#"{"progress":100,"stage":"finished"}"#).unwrap();

        assert!(runtime.cleanup_job_registry().unwrap() >= 1);
        assert!(!progress_path.exists());
        let _ = fs::remove_file(job_store_path(1602));
    }

    #[test]
    fn enqueued_image_jobs_finish_through_worker_state() {
        let _guard = job_store_test_lock();
        let source = r#"
            fn main() {}
        "#;
        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        let mut runtime = Runtime::new(&program);
        runtime.next_job_id = 2201;
        let _ = fs::remove_file(job_store_path(2201));
        let model = ImageModelValue {
            provider: ImageModelProvider::Native,
            model: "native".to_string(),
        };

        let job = runtime
            .enqueue_image_job(model, "objective oxide".to_string())
            .unwrap();
        let finished = runtime.await_job(job.id).unwrap();

        assert_eq!(finished.status, JobStatus::Failed);
        assert_eq!(finished.progress, 100);
        assert_eq!(finished.stage, "finished");
        assert!(
            finished
                .result
                .unwrap()
                .contains("backend is not installed")
        );
        let _ = fs::remove_file(job_store_path(job.id));
    }

    #[test]
    fn queue_limit_rejects_excess_active_jobs() {
        let _guard = job_store_test_lock();
        let _ = fs::remove_file(job_store_path(1201));
        let _ = fs::remove_file(job_store_path(1202));
        let source = r#"
            fn main() {}
        "#;
        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        let mut options = RuntimeOptions::default();
        options
            .settings
            .insert("jobs.max_active".to_string(), "1".to_string());
        let mut runtime = Runtime::with_options(&program, options);

        runtime
            .persist_job(&JobValue {
                id: 1201,
                name: "busy".to_string(),
                status: JobStatus::Running,
                progress: 25,
                stage: "generating".to_string(),
                result: None,
                on_complete: None,
                created_at: 1000,
                updated_at: 1000,
            })
            .unwrap();
        let error = runtime
            .enqueue_image_job(
                ImageModelValue {
                    provider: ImageModelProvider::Native,
                    model: "native".to_string(),
                },
                "objective oxide".to_string(),
            )
            .unwrap_err();

        assert!(error.message.contains("job queue is full"));
        let _ = fs::remove_file(job_store_path(1201));
        let _ = fs::remove_file(job_store_path(1202));
    }

    #[test]
    fn worker_admission_allocates_ids_from_the_persisted_registry() {
        let _guard = job_store_test_lock();
        let first_id = next_persisted_job_id().max(9_000_000_001) + 10;
        let second_id = first_id + 1;
        let _ = fs::remove_file(job_store_path(first_id));
        let _ = fs::remove_file(job_store_path(second_id));

        let source = r#"
            fn main() {}
        "#;
        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        let mut first_runtime = Runtime::new(&program);
        first_runtime.next_job_id = first_id;

        let first = first_runtime.admit_worker_job("first").unwrap();
        let mut second_runtime = Runtime::new(&program);
        let second = second_runtime.admit_worker_job("second").unwrap();

        assert_eq!(first.id, first_id);
        assert_eq!(second.id, second_id);
        assert!(job_store_path(first.id).exists());
        assert!(job_store_path(second.id).exists());

        let _ = fs::remove_file(job_store_path(first_id));
        let _ = fs::remove_file(job_store_path(second_id));
    }

    #[test]
    fn job_admission_file_lock_serializes_contenders() {
        let _guard = job_store_test_lock();
        let held = acquire_job_admission_file_lock().unwrap();
        let (sender, receiver) = std::sync::mpsc::sync_channel(1);
        let contender = thread::spawn(move || {
            let lock = acquire_job_admission_file_lock();
            sender.send(lock.is_ok()).unwrap();
        });

        assert!(receiver.recv_timeout(Duration::from_millis(50)).is_err());
        drop(held);
        assert!(receiver.recv_timeout(Duration::from_secs(1)).unwrap());
        contender.join().unwrap();
    }

    #[test]
    fn recovery_marks_running_jobs_failed() {
        let _guard = job_store_test_lock();
        let _ = fs::remove_file(job_store_path(1301));
        let source = r#"
            fn main() {}
        "#;
        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        let mut runtime = Runtime::new(&program);
        runtime
            .persist_job(&JobValue {
                id: 1301,
                name: "interrupted".to_string(),
                status: JobStatus::Running,
                progress: 25,
                stage: "generating".to_string(),
                result: None,
                on_complete: None,
                created_at: 1000,
                updated_at: 1000,
            })
            .unwrap();

        let mut fresh = Runtime::new(&program);
        assert!(fresh.recover_interrupted_jobs().unwrap() >= 1);
        let job = fresh.job_by_id(1301).unwrap();
        assert_eq!(job.status, JobStatus::Failed);
        assert_eq!(job.progress, 100);
        assert_eq!(job.stage, "interrupted");
        assert_eq!(
            job.result,
            Some("worker interrupted before completion".to_string())
        );
        let _ = fs::remove_file(job_store_path(1301));
    }

    #[test]
    fn runs_api_shape_example() {
        let source = include_str!("../../../examples/api.oox");
        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        let mut runtime = Runtime::new(&program);

        assert_eq!(runtime.run_main().unwrap(), Value::Unit);
        assert_eq!(runtime.take_output(), vec![r#"{"ok":true}"#.to_string()]);
    }

    #[test]
    fn source_runtime_records_rest_mutation_routes() {
        let source = r#"
            fn handler(request: Request) -> Response {
                return Response.text([request method]);
            }

            fn main() -> Api {
                let app = Api.new();
                [app put: "/record" use: handler];
                [app patch: "/record" use: handler];
                [app delete: "/record" use: handler];
                return app;
            }
        "#;
        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        let mut runtime = Runtime::new(&program);

        assert_eq!(
            runtime.run_main().unwrap(),
            Value::Api(ApiValue {
                routes: vec![
                    Route {
                        method: "PUT".to_string(),
                        path: "/record".to_string(),
                        handler: "handler".to_string(),
                    },
                    Route {
                        method: "PATCH".to_string(),
                        path: "/record".to_string(),
                        handler: "handler".to_string(),
                    },
                    Route {
                        method: "DELETE".to_string(),
                        path: "/record".to_string(),
                        handler: "handler".to_string(),
                    },
                ],
            })
        );
    }

    #[test]
    fn remote_tools_register_allowlisted_handlers_and_escape_payloads() {
        let source = r#"
            fn main() {
                let tool = Tool.registerRemote("catalog", "catalog.internal:8080", "/tool");
                println([tool name]);
            }
        "#;
        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        let mut options = RuntimeOptions::default();
        options.settings.insert(
            "network.allowed_hosts".to_string(),
            "catalog.internal:8080".to_string(),
        );
        let mut runtime = Runtime::with_options(&program, options);

        runtime.run_main().unwrap();

        assert_eq!(
            runtime.tools.get("catalog"),
            Some(&ToolHandler::Remote {
                address: "catalog.internal:8080".to_string(),
                path: "/tool".to_string(),
            })
        );
        assert_eq!(
            remote_tool_request_body("find \"red\" jacket").unwrap(),
            r#"{"input":"find \"red\" jacket"}"#
        );
        assert_eq!(runtime.take_output(), vec!["catalog".to_string()]);
    }

    #[test]
    fn remote_tools_require_an_explicit_outbound_allowlist() {
        let source = r#"
            fn main() {
                Tool.registerRemote("catalog", "catalog.internal:8080", "/tool");
            }
        "#;
        assert!(compiler_typecheck_for_host(source).is_ok());
        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        let mut runtime = Runtime::new(&program);

        let error = runtime.run_main().unwrap_err();

        assert!(error.message.contains("network.allowed_hosts"));
    }

    #[test]
    fn bytecode_vm_routes_allowlisted_remote_tools() {
        let listener = match TcpListener::bind("127.0.0.1:0") {
            Ok(listener) => listener,
            Err(error) if error.kind() == std::io::ErrorKind::PermissionDenied => return,
            Err(error) => panic!("failed to bind remote tool mock: {error}"),
        };
        let endpoint = listener.local_addr().unwrap().to_string();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let request = read_http_request(&mut stream, MAX_REQUEST_BYTES).unwrap();
            assert!(request.starts_with("POST /tool HTTP/1.1"));
            assert!(request.ends_with("{\"input\":\"find \\\"oxide\\\"\"}"));
            let body = "remote-result";
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            )
            .unwrap();
            stream.flush().unwrap();
        });
        let source = format!(
            r#"
            fn main() {{
                let tool = Tool.registerRemote("catalog", "{endpoint}", "/tool");
                println([tool name]);
                println([tool invoke: "find \"oxide\""]);
                println(Tool.available());
                let named = Tool.named("catalog");
                println([named name]);
            }}
        "#
        );
        let bytecode = compiler_bytecode_for_host(&source).unwrap();
        let output = execute_bytecode_for_host_with_settings(
            &bytecode,
            HashMap::from([("network.allowed_hosts".to_string(), endpoint)]),
        )
        .unwrap();

        assert_eq!(
            output,
            vec![
                "catalog".to_string(),
                "remote-result".to_string(),
                "catalog".to_string(),
                "catalog".to_string(),
            ]
        );
        server.join().unwrap();
    }

    #[test]
    fn bytecode_vm_rejects_remote_tools_outside_the_allowlist() {
        let bytecode = compiler_bytecode_for_host(
            r#"
            fn main() {
                Tool.registerRemote("catalog", "catalog.internal:8080", "/tool");
            }
        "#,
        )
        .unwrap();

        let error = execute_bytecode_for_host(&bytecode).unwrap_err();

        assert!(error.contains("network.allowed_hosts"));
    }

    #[test]
    fn runs_async_job_notification_example() {
        let source = include_str!("../../../examples/async-job.oox");
        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        let mut runtime = Runtime::new(&program);

        assert_eq!(runtime.run_main().unwrap(), Value::Unit);
        assert_eq!(
            runtime.take_output(),
            vec![
                "pending".to_string(),
                "image-generation".to_string(),
                "complete".to_string(),
                "done".to_string(),
                "complete".to_string()
            ]
        );
    }

    #[test]
    fn bytecode_vm_runs_generic_async_job_notification_example() {
        let source = include_str!("../../../examples/async-job.oox");
        let bytecode = compiler_bytecode_for_host(source).unwrap();

        assert!(bytecode.contains("call Job.start 1"));
        assert_eq!(
            execute_bytecode_for_host(&bytecode).unwrap(),
            vec![
                "pending".to_string(),
                "image-generation".to_string(),
                "complete".to_string(),
                "done".to_string(),
                "complete".to_string(),
            ]
        );
    }

    #[test]
    fn bytecode_vm_runs_durable_job_registry_example() {
        let source = include_str!("../../../examples/durable-jobs.oox");
        let bytecode = compiler_bytecode_for_host(source).unwrap();

        assert!(bytecode.contains("call Job.status 1"));
        assert!(bytecode.contains("call Job.cancel 1"));
        assert_eq!(
            execute_bytecode_for_host(&bytecode).unwrap(),
            vec![
                "pending".to_string(),
                "complete".to_string(),
                "complete".to_string(),
                "media/generated/thumb.png".to_string(),
                "canceled".to_string(),
                "canceled".to_string(),
            ]
        );
    }

    #[test]
    fn extracts_ollama_response_field() {
        let json = r#"{"model":"llama3.1","response":"hello\nthere","done":true}"#;
        assert_eq!(
            extract_json_string_field(json, "response"),
            Some("hello\nthere".to_string())
        );
    }

    #[test]
    fn ollama_requests_retry_transient_responses_with_a_bounded_budget() {
        let listener = match TcpListener::bind("127.0.0.1:0") {
            Ok(listener) => listener,
            Err(error) if error.kind() == std::io::ErrorKind::PermissionDenied => return,
            Err(error) => panic!("failed to bind mock Ollama provider: {error}"),
        };
        let endpoint = listener.local_addr().unwrap().to_string();
        let server = thread::spawn(move || {
            for (status, body) in [
                ("503 Service Unavailable", "temporary"),
                ("200 OK", "ready"),
            ] {
                let (mut stream, _) = listener.accept().unwrap();
                let request = read_http_request(&mut stream, MAX_REQUEST_BYTES).unwrap();
                assert!(request.starts_with("POST /api/generate HTTP/1.1"));
                write!(
                    stream,
                    "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                )
                .unwrap();
                stream.flush().unwrap();
            }
        });

        let response = ollama_post_with_retry(&endpoint, "/api/generate", b"{}", 1).unwrap();

        assert_eq!(response.status, 200);
        assert_eq!(response.body, "ready");
        server.join().unwrap();
    }

    #[test]
    fn ollama_requests_do_not_retry_non_transient_responses() {
        let listener = match TcpListener::bind("127.0.0.1:0") {
            Ok(listener) => listener,
            Err(error) if error.kind() == std::io::ErrorKind::PermissionDenied => return,
            Err(error) => panic!("failed to bind mock Ollama provider: {error}"),
        };
        let endpoint = listener.local_addr().unwrap().to_string();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let request = read_http_request(&mut stream, MAX_REQUEST_BYTES).unwrap();
            assert!(request.starts_with("POST /api/generate HTTP/1.1"));
            let body = "invalid request";
            write!(
                stream,
                "HTTP/1.1 400 Bad Request\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            )
            .unwrap();
            stream.flush().unwrap();
        });

        let response = ollama_post_with_retry(&endpoint, "/api/generate", b"{}", 3).unwrap();

        assert_eq!(response.status, 400);
        assert_eq!(response.body, "invalid request");
        server.join().unwrap();
    }

    #[test]
    fn parses_http_body() {
        let raw = "POST /ask HTTP/1.1\r\nContent-Length: 5\r\n\r\nhello";
        assert_eq!(parse_http_body(raw), "hello");
    }

    #[test]
    fn reads_named_cookies_from_validated_headers() {
        let headers = parse_http_headers(
            "GET / HTTP/1.1\r\nCookie: session=signed-value; theme=dark\r\n\r\n",
        )
        .unwrap();
        assert_eq!(
            request_cookie(&headers, "session"),
            Some("signed-value".to_string())
        );
        assert_eq!(request_cookie(&headers, "theme"), Some("dark".to_string()));
        assert_eq!(request_cookie(&headers, "missing"), None);
        assert_eq!(request_cookie(&headers, "bad name"), None);
        assert_eq!(
            headers.get("cookie"),
            Some(&"session=signed-value; theme=dark".to_string())
        );
    }

    #[test]
    fn request_framing_rejects_ambiguous_or_unsupported_headers() {
        assert_eq!(
            request_content_length("POST / HTTP/1.1\r\nContent-Length: 5\r\n").unwrap(),
            5
        );
        assert_eq!(
            request_content_length("POST / HTTP/1.1\r\nContent-Length: 5\r\nContent-Length: 5\r\n")
                .unwrap(),
            5
        );
        assert_eq!(
            request_content_length("POST / HTTP/1.1\r\nContent-Length: 5\r\nContent-Length: 6\r\n")
                .unwrap_err()
                .message,
            "conflicting content-length headers"
        );
        assert_eq!(
            request_content_length("POST / HTTP/1.1\r\nTransfer-Encoding: chunked\r\n")
                .unwrap_err()
                .message,
            "transfer-encoding is not supported"
        );
    }

    #[test]
    fn response_security_headers_are_enabled() {
        assert!(HTTP_RESPONSE_SECURITY_HEADERS.contains("X-Content-Type-Options: nosniff"));
        assert!(HTTP_RESPONSE_SECURITY_HEADERS.contains("X-Frame-Options: DENY"));
        assert!(HTTP_RESPONSE_SECURITY_HEADERS.contains("Referrer-Policy: no-referrer"));
        assert!(
            HTTP_RESPONSE_SECURITY_HEADERS.contains("Cross-Origin-Resource-Policy: same-origin")
        );
        assert!(HTTP_RESPONSE_SECURITY_HEADERS.contains("Content-Security-Policy:"));
        assert!(HTTP_RESPONSE_SECURITY_HEADERS.contains("object-src 'none'"));
        assert!(HTTP_RESPONSE_SECURITY_HEADERS.contains("Permissions-Policy:"));
    }

    #[test]
    fn redirects_require_safe_local_targets() {
        assert!(validate_redirect_target("/signin").is_ok());
        assert!(validate_redirect_target("//outside.example").is_err());
        assert!(validate_redirect_target("https://outside.example").is_err());
        assert!(validate_redirect_target("/safe\r\nLocation: /outside").is_err());
    }

    #[test]
    fn outbound_http_requires_a_valid_explicit_allowlist() {
        let mut parser = Parser::new("fn main() {}").unwrap();
        let program = parser.parse_program().unwrap();
        let mut options = RuntimeOptions::default();
        options.settings.insert(
            "network.allowed_hosts".to_string(),
            "payments.example.test:443,127.0.0.1:8080".to_string(),
        );
        let runtime = Runtime::with_options(&program, options);

        assert!(
            runtime
                .require_allowed_outbound_address("payments.example.test:443")
                .is_ok()
        );
        assert!(
            runtime
                .require_allowed_outbound_address("payments.example.test:444")
                .is_err()
        );
        assert!(
            runtime
                .require_allowed_outbound_address("https://payments.example.test:443")
                .is_err()
        );
        assert!(is_valid_outbound_address("127.0.0.1:8080"));
        assert!(!is_valid_outbound_address("payments.example.test"));
        assert!(!is_valid_outbound_address("payments.example.test:0"));
        assert!(validate_peer_name("image-worker_01").is_ok());
        assert!(validate_peer_name("bad peer").is_err());
        assert!(validate_peer_address("workers.example.test:443").is_ok());
        assert!(validate_peer_address("https://workers.example.test:443").is_err());
        assert!(validate_peer_address("workers.example.test:443\r\nHost: attacker").is_err());
        assert!(validate_outbound_http_path("/v1/checkout?mode=payment").is_ok());
        assert!(validate_outbound_http_path("https://payments.example.test/v1").is_err());
        assert!(validate_outbound_http_path("/v1\r\nHost: attacker").is_err());
        assert!(open_outbound_http_stream("https://payments.example.test:443", "/v1").is_err());
        let oversized = vec![0; MAX_OUTBOUND_HTTP_BODY_BYTES + 1];
        let error = http_post("invalid", "/v1", "application/json", &oversized).unwrap_err();
        assert!(error.message.contains("outbound HTTP body exceeds"));

        let source = r#"
            fn main() {
                let response = Http.post("payments.example.test:443", "/v1/checkout", "{}");
                println(response);
            }
        "#;
        assert!(compiler_typecheck_for_host(source).is_ok());
    }

    #[test]
    fn service_advertise_rejects_invalid_peer_identity() {
        let source = r#"
            fn main() {
                Service.advertise("bad peer", "https://workers.example.test:443");
            }
        "#;
        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        let mut runtime = Runtime::new(&program);

        let error = runtime.run_main().unwrap_err();

        assert!(error.message.contains("service name must contain"));
    }

    #[test]
    fn hosted_checkout_redirects_are_limited_to_the_configured_https_origin() {
        let origin = normalize_payment_checkout_origin("https://checkout.example.test/").unwrap();
        assert_eq!(origin, "https://checkout.example.test");
        assert!(
            validate_payment_checkout_target(
                "https://checkout.example.test/session/cs_123",
                &origin
            )
            .is_ok()
        );
        assert!(
            validate_payment_checkout_target(
                "https://checkout.example.test.evil/session/cs_123",
                &origin
            )
            .is_err()
        );
        assert!(
            validate_payment_checkout_target(
                "http://checkout.example.test/session/cs_123",
                &origin
            )
            .is_err()
        );
        assert!(normalize_payment_checkout_origin("http://checkout.example.test").is_err());
    }

    #[test]
    fn checkout_sessions_use_bounded_https_configuration_and_escaped_payloads() {
        assert_eq!(
            normalize_payment_provider_api_url("https://payments.example.test/v1/checkout")
                .unwrap(),
            "https://payments.example.test/v1/checkout"
        );
        assert!(normalize_payment_provider_api_url("http://payments.example.test/v1").is_err());
        assert!(
            normalize_payment_provider_api_url("https://user@payments.example.test/v1").is_err()
        );
        assert!(normalize_payment_provider_api_url("https://payments.example.test").is_err());
        assert!(is_valid_http_header_value("secret-value-1234"));
        assert!(!is_valid_http_header_value("secret\r\nInjected: true"));

        let body = checkout_request_body("order-\"42\"", 2599, "/complete", "/cancel").unwrap();
        let payload = serde_json::from_str::<JsonValue>(&body).unwrap();
        assert_eq!(payload["orderId"], "order-\"42\"");
        assert_eq!(payload["amount"], 2599);
        assert_eq!(payload["successPath"], "/complete");
        assert_eq!(payload["cancelPath"], "/cancel");
        assert!(checkout_request_body("", 1, "/complete", "/cancel").is_err());
        assert!(checkout_request_body("order-1", 0, "/complete", "/cancel").is_err());
        assert!(checkout_request_body("order-1", 1, "https://outside.test", "/cancel").is_err());

        let source = r#"
            fn checkout() -> Response {
                return Payment.createCheckout("order-1", 2599, "/complete", "/cancel");
            }

            fn main() {}
        "#;
        assert!(compiler_typecheck_for_host(source).is_ok());
    }

    #[test]
    fn payment_checkout_redirect_produces_a_provider_redirect_response() {
        let source = r#"
            fn checkout() -> Response {
                return Payment.checkoutRedirect("https://checkout.example.test/session/cs_123");
            }

            fn main() {}
        "#;
        assert!(compiler_typecheck_for_host(source).is_ok());
        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        let mut options = RuntimeOptions::default();
        options.settings.insert(
            "payment.checkout_origin".to_string(),
            "https://checkout.example.test".to_string(),
        );
        let mut runtime = Runtime::with_options(&program, options);

        assert!(matches!(
            runtime.call_function("checkout", Vec::new()).unwrap(),
            Value::Response(ResponseValue {
                status: 303,
                body: ResponseBody::Redirect(target),
                ..
            }) if target == "https://checkout.example.test/session/cs_123"
        ));
    }

    #[test]
    fn session_cookies_have_secure_fixed_attributes() {
        assert_eq!(
            secure_session_cookie("session", "signed-session-id").unwrap(),
            "session=signed-session-id; Path=/; HttpOnly; Secure; SameSite=Lax"
        );
        assert!(secure_session_cookie("bad name", "token").is_err());
        assert!(secure_session_cookie("session", "bad;value").is_err());
        assert!(secure_session_cookie("session", "line\r\nbreak").is_err());
    }

    #[test]
    fn signed_sessions_reject_tampering() {
        let secret = "0123456789abcdef0123456789abcdef";
        let token = issue_session_token(secret, "buyer-42", 60_000).unwrap();
        assert_eq!(session_subject(secret, &token).unwrap(), "buyer-42");
        assert!(session_subject(secret, &format!("{token}x")).is_err());
        assert!(session_subject("abcdef0123456789abcdef0123456789", &token).is_err());
    }

    #[test]
    fn payment_webhook_signatures_require_exact_payload_and_secret() {
        let secret = "0123456789abcdef0123456789abcdef";
        let payload = "{\"id\":\"evt-1\",\"type\":\"payment.paid\"}";
        let signature = base64_url_encode(&session_signature(secret, payload.as_bytes()).unwrap());
        assert!(verify_webhook_signature(secret, payload, &signature));
        assert!(!verify_webhook_signature(
            secret,
            "{\"id\":\"evt-2\"}",
            &signature
        ));
        assert!(!verify_webhook_signature(
            "abcdef0123456789abcdef0123456789",
            payload,
            &signature
        ));
    }

    #[test]
    fn payment_webhook_timestamps_require_a_fresh_signed_request() {
        let secret = "0123456789abcdef0123456789abcdef";
        let payload = "{\"id\":\"evt-2\",\"type\":\"payment.paid\"}";
        let signature = base64_url_encode(&session_signature(secret, payload.as_bytes()).unwrap());

        assert!(verify_webhook_signature_at(
            secret, payload, &signature, 1_000_000, 1_000_100, 300_000
        ));
        assert!(!verify_webhook_signature_at(
            secret, payload, &signature, 699_999, 1_000_000, 300_000
        ));
        assert!(!verify_webhook_signature_at(
            secret, payload, &signature, -1, 1_000_000, 300_000
        ));
    }

    #[test]
    fn signed_sessions_preserve_validated_role_claims() {
        let secret = "0123456789abcdef0123456789abcdef";
        let token =
            issue_session_token_with_role(secret, "operator-7", "administrator", 60_000).unwrap();
        assert_eq!(session_role(secret, &token).unwrap(), "administrator");
        assert!(session_has_role(secret, &token, "administrator"));
        assert!(!session_has_role(secret, &token, "buyer"));
        assert!(!session_has_role(secret, &token, "admin role"));
        assert!(issue_session_token_with_role(secret, "operator-7", "admin role", 60_000).is_err());
    }

    #[test]
    fn csrf_tokens_are_bound_to_their_verified_session() {
        let secret = "0123456789abcdef0123456789abcdef";
        let session = issue_session_token(secret, "buyer-42", 60_000).unwrap();
        let other = issue_session_token(secret, "buyer-99", 60_000).unwrap();
        let token = issue_csrf_token(secret, &session, 60_000).unwrap();
        assert!(validate_csrf_token(secret, &session, &token));
        assert!(!validate_csrf_token(secret, &other, &token));
        assert!(!validate_csrf_token(secret, &session, &format!("{token}x")));
    }

    #[test]
    fn compiler_typechecks_session_and_cookie_security_calls() {
        let source = r#"
            fn save(request: Request) -> Response {
                let session = [request cookie: "session"];
                let signature = [request header: "x-provider-signature"];
                let rawBody = [request body];
                let token = Session.csrf(session);
                let valid = Session.validateCsrf(session, token);
                let roleSession = Session.issueRole("buyer-42", "buyer");
                let role = Session.role(roleSession);
                let allowed = Session.hasRole(roleSession, "buyer");
                return Response.text("ok");
            }
        "#;
        let result = compiler_typecheck_for_host(source);
        assert!(result.is_ok(), "{result:?}");
    }

    #[test]
    fn audit_records_reject_multiline_fields() {
        assert!(record_audit_event("buyer-42", "order.created", "order-7").is_ok());
        assert!(record_audit_event("buyer\n42", "order.created", "order-7").is_err());
    }

    #[test]
    fn automatic_health_response_reports_ok() {
        let response = health_response(3);

        assert_eq!(response.status, 200);
        assert_eq!(response.content_type, "application/json");
        assert_eq!(
            response_text(&response).unwrap(),
            r#"{"status":"ok","routes":3,"service":"objective-oxide"}"#
        );
    }

    #[test]
    fn metrics_response_reports_low_cardinality_server_counters() {
        let mut parser = Parser::new("fn main() {}").unwrap();
        let program = parser.parse_program().unwrap();
        let mut runtime = Runtime::new(&program);
        runtime.record_http_response(200, 120);
        runtime.record_http_response(404, 30);
        runtime.record_http_response(503, 50);

        let response = runtime.metrics_response();

        assert_eq!(response.status, 200);
        assert_eq!(
            response.content_type,
            "text/plain; version=0.0.4; charset=utf-8"
        );
        let body = response_text(&response).unwrap();
        assert!(body.contains("objective_oxide_http_requests_total 3"));
        assert!(body.contains("objective_oxide_http_responses_total{status_class=\"2xx\"} 1"));
        assert!(body.contains("objective_oxide_http_responses_total{status_class=\"4xx\"} 1"));
        assert!(body.contains("objective_oxide_http_responses_total{status_class=\"5xx\"} 1"));
        assert!(body.contains("objective_oxide_http_response_bytes_total 200"));
        assert!(body.contains("objective_oxide_runtime_uptime_seconds"));
        assert!(body.contains("objective_oxide_jobs_active"));
    }

    #[test]
    fn diagnostics_require_the_configured_admin_token() {
        let mut parser = Parser::new("fn main() {}").unwrap();
        let program = parser.parse_program().unwrap();
        let mut runtime = Runtime::new(&program);

        assert_eq!(
            runtime
                .diagnostics_response("GET", "/metrics", &HashMap::new())
                .unwrap()
                .status,
            404
        );

        let mut options = RuntimeOptions::default();
        options.settings.insert(
            "server.admin_token".to_string(),
            "administrative-token".to_string(),
        );
        let mut runtime = Runtime::with_options(&program, options);
        let mut rejected = HashMap::new();
        rejected.insert("x-oox-admin-token".to_string(), "wrong-token".to_string());
        assert_eq!(
            runtime
                .diagnostics_response("GET", "/peers", &rejected)
                .unwrap()
                .status,
            404
        );

        let mut authorized = HashMap::new();
        authorized.insert(
            "x-oox-admin-token".to_string(),
            "administrative-token".to_string(),
        );
        let response = runtime
            .diagnostics_response("GET", "/metrics", &authorized)
            .unwrap();
        assert_eq!(response.status, 200);
        assert!(
            response_text(&response)
                .unwrap()
                .contains("objective_oxide_http_requests_total")
        );
    }

    #[test]
    fn fixed_time_equal_requires_exact_values() {
        assert!(fixed_time_equal("correct", "correct"));
        assert!(!fixed_time_equal("correct", "incorrect"));
        assert!(!fixed_time_equal("correct", "correct!"));
    }

    #[test]
    fn job_response_reports_persisted_progress_state() {
        let _guard = job_store_test_lock();
        let _ = fs::remove_file(job_store_path(1401));
        let mut parser = Parser::new("fn main() {}").unwrap();
        let program = parser.parse_program().unwrap();
        let mut runtime = Runtime::new(&program);
        runtime
            .persist_job(&JobValue {
                id: 1401,
                name: "image-generation".to_string(),
                status: JobStatus::Running,
                progress: 25,
                stage: "generating".to_string(),
                result: Some("working".to_string()),
                on_complete: None,
                created_at: 1000,
                updated_at: 2000,
            })
            .unwrap();

        let response = runtime.job_response("/jobs/1401");

        assert_eq!(response.status, 200);
        assert_eq!(response.content_type, "application/json");
        assert_eq!(
            response_text(&response).unwrap(),
            r#"{"id":1401,"name":"image-generation","status":"running","progress":25,"stage":"generating","result":"working","createdAt":1000,"updatedAt":2000}"#
        );
        let _ = fs::remove_file(job_store_path(1401));
    }

    #[test]
    fn job_response_refreshes_stale_memory_from_persisted_worker_state() {
        let _guard = job_store_test_lock();
        let _ = fs::remove_file(job_store_path(1403));
        let mut parser = Parser::new("fn main() {}").unwrap();
        let program = parser.parse_program().unwrap();
        let mut runtime = Runtime::new(&program);
        runtime
            .persist_job(&JobValue {
                id: 1403,
                name: "image-generation".to_string(),
                status: JobStatus::Pending,
                progress: 0,
                stage: "queued".to_string(),
                result: None,
                on_complete: None,
                created_at: 1000,
                updated_at: 1000,
            })
            .unwrap();
        save_job(&JobValue {
            id: 1403,
            name: "image-generation".to_string(),
            status: JobStatus::Complete,
            progress: 100,
            stage: "finished".to_string(),
            result: Some("done".to_string()),
            on_complete: None,
            created_at: 1000,
            updated_at: 2000,
        })
        .unwrap();

        let response = runtime.job_response("/jobs/1403");

        assert_eq!(response.status, 200);
        assert!(
            response_text(&response)
                .unwrap()
                .contains("\"status\":\"complete\"")
        );
        assert!(
            response_text(&response)
                .unwrap()
                .contains("\"result\":\"done\"")
        );
        let _ = fs::remove_file(job_store_path(1403));
    }

    #[test]
    fn peer_registry_persists_across_runtime_instances() {
        let _guard = job_store_test_lock();
        let _ = fs::remove_file(peer_store_path("persisted-test-peer"));
        let source = r#"
            fn main() {
                let peer = Service.advertise("persisted-test-peer", "127.0.0.1:7777");
                println([peer address]);
            }
        "#;
        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        let mut runtime = Runtime::new(&program);

        runtime.run_main().unwrap();
        let fresh = Runtime::new(&program);
        let peer = fresh.services.get("persisted-test-peer").unwrap();

        assert_eq!(peer.address, "127.0.0.1:7777");
        assert!(peer.created_at > 0);
        assert!(peer.updated_at >= peer.created_at);
        let registry = peer_registry_json(&fresh.services);
        assert!(registry.contains(r#""name":"persisted-test-peer""#));
        assert!(registry.contains(r#""address":"127.0.0.1:7777""#));
        let _ = fs::remove_file(peer_store_path("persisted-test-peer"));
    }

    #[test]
    fn peer_registry_response_reports_timestamped_peers() {
        let _guard = job_store_test_lock();
        let _ = fs::remove_file(peer_store_path("route-test-peer"));
        let mut parser = Parser::new("fn main() {}").unwrap();
        let program = parser.parse_program().unwrap();
        let mut runtime = Runtime::new(&program);
        let peer = PeerValue {
            name: "route-test-peer".to_string(),
            address: "127.0.0.1:8888".to_string(),
            created_at: 1000,
            updated_at: 2000,
            healthy: true,
            last_status: 200,
            last_error: String::new(),
            last_health_at: 3000,
        };
        save_peer(&peer).unwrap();
        runtime.services.insert(peer.name.clone(), peer);

        let response = runtime.peer_registry_response();

        assert_eq!(response.status, 200);
        assert_eq!(response.content_type, "application/json");
        assert!(response_text(&response)
            .unwrap()
            .contains(r#"{"name":"route-test-peer","address":"127.0.0.1:8888","createdAt":1000,"updatedAt":2000,"healthy":true,"lastStatus":200,"lastError":"","lastHealthAt":3000}"#));
        let _ = fs::remove_file(peer_store_path("route-test-peer"));
    }

    #[test]
    fn peer_health_response_refreshes_cached_health() {
        let _guard = job_store_test_lock();
        let _ = fs::remove_file(peer_store_path("health-test-peer"));
        let mut parser = Parser::new("fn main() {}").unwrap();
        let program = parser.parse_program().unwrap();
        let mut runtime = Runtime::new(&program);
        runtime.services.clear();
        runtime.services.insert(
            "health-test-peer".to_string(),
            PeerValue {
                name: "health-test-peer".to_string(),
                address: "127.0.0.1:1".to_string(),
                created_at: 1000,
                updated_at: 1000,
                healthy: true,
                last_status: 200,
                last_error: String::new(),
                last_health_at: 1000,
            },
        );

        let response = runtime.peer_health_response();
        let peer = runtime.services.get("health-test-peer").unwrap();

        assert_eq!(response.status, 200);
        assert!(!peer.healthy);
        assert_eq!(peer.last_status, 0);
        assert!(peer.last_health_at > 1000);
        assert!(!peer.last_error.is_empty());
        let persisted = load_peer(&peer_store_path("health-test-peer"))
            .unwrap()
            .unwrap();
        assert_eq!(persisted.last_health_at, peer.last_health_at);
        let _ = fs::remove_file(peer_store_path("health-test-peer"));
    }

    #[test]
    fn route_peer_selects_first_healthy_peer_by_recent_health() {
        let _guard = job_store_test_lock();
        let mut parser = Parser::new("fn main() {}").unwrap();
        let program = parser.parse_program().unwrap();
        let mut runtime = Runtime::new(&program);
        runtime.services.clear();
        let now = now_epoch_ms();
        runtime.services.insert(
            "stale".to_string(),
            PeerValue {
                name: "stale".to_string(),
                address: "127.0.0.1:7001".to_string(),
                created_at: 1000,
                updated_at: 1000,
                healthy: true,
                last_status: 200,
                last_error: String::new(),
                last_health_at: now - SERVER_PEER_HEALTH_TTL_MS as i64 - 1,
            },
        );
        runtime.services.insert(
            "fresh".to_string(),
            PeerValue {
                name: "fresh".to_string(),
                address: "127.0.0.1:7002".to_string(),
                created_at: 1000,
                updated_at: 2000,
                healthy: true,
                last_status: 200,
                last_error: String::new(),
                last_health_at: now,
            },
        );

        let peer = runtime.route_peer("first-healthy").unwrap();

        assert_eq!(peer.name, "fresh");
        assert_eq!(peer.address, "127.0.0.1:7002");
    }

    #[test]
    fn route_peer_round_robins_only_healthy_peers() {
        let mut parser = Parser::new("fn main() {}").unwrap();
        let program = parser.parse_program().unwrap();
        let mut runtime = Runtime::new(&program);
        runtime.services.clear();
        let now = now_epoch_ms();
        for (name, address, healthy) in [
            ("alpha", "127.0.0.1:7101", true),
            ("beta", "127.0.0.1:7102", true),
            ("offline", "127.0.0.1:7103", false),
        ] {
            runtime.services.insert(
                name.to_string(),
                PeerValue {
                    name: name.to_string(),
                    address: address.to_string(),
                    created_at: 1_000,
                    updated_at: 1_000,
                    healthy,
                    last_status: if healthy { 200 } else { 0 },
                    last_error: String::new(),
                    last_health_at: now,
                },
            );
        }

        let first = runtime.route_peer("round-robin").unwrap();
        let second = runtime.route_peer("round-robin").unwrap();
        let third = runtime.route_peer("round-robin").unwrap();

        assert_eq!(first.name, "alpha");
        assert_eq!(second.name, "beta");
        assert_eq!(third.name, "alpha");
    }

    #[test]
    fn route_peer_rejects_stale_healthy_state() {
        let mut parser = Parser::new("fn main() {}").unwrap();
        let program = parser.parse_program().unwrap();
        let mut runtime = Runtime::new(&program);
        runtime.services.clear();
        runtime.services.insert(
            "expired".to_string(),
            PeerValue {
                name: "expired".to_string(),
                address: "127.0.0.1:7104".to_string(),
                created_at: 1_000,
                updated_at: 1_000,
                healthy: true,
                last_status: 200,
                last_error: String::new(),
                last_health_at: now_epoch_ms() - SERVER_PEER_HEALTH_TTL_MS as i64 - 1,
            },
        );

        assert_eq!(
            runtime.route_peer("first-healthy").unwrap_err().message,
            "no healthy peers available"
        );
        assert_eq!(
            runtime.route_peer("round-robin").unwrap_err().message,
            "no healthy peers available"
        );
    }

    #[test]
    fn route_peer_rejects_unknown_policy() {
        let mut parser = Parser::new("fn main() {}").unwrap();
        let program = parser.parse_program().unwrap();
        let mut runtime = Runtime::new(&program);

        let error = runtime.route_peer("random").unwrap_err();

        assert_eq!(error.message, "unknown routing policy `random`");
    }

    #[test]
    fn job_list_response_reports_jobs_newest_first_and_filters_status() {
        let _guard = job_store_test_lock();
        let _ = fs::remove_file(job_store_path(9_000_000_001));
        let _ = fs::remove_file(job_store_path(9_000_000_002));
        let _ = fs::remove_file(job_store_path(9_000_000_003));
        let mut parser = Parser::new("fn main() {}").unwrap();
        let program = parser.parse_program().unwrap();
        let mut runtime = Runtime::new(&program);
        runtime
            .persist_job(&JobValue {
                id: 9_000_000_001,
                name: "first".to_string(),
                status: JobStatus::Complete,
                progress: 100,
                stage: "finished".to_string(),
                result: Some("done".to_string()),
                on_complete: None,
                created_at: 1000,
                updated_at: i64::MAX - 1,
            })
            .unwrap();
        runtime
            .persist_job(&JobValue {
                id: 9_000_000_002,
                name: "second".to_string(),
                status: JobStatus::Running,
                progress: 50,
                stage: "denoising".to_string(),
                result: None,
                on_complete: None,
                created_at: 1000,
                updated_at: i64::MAX - 2,
            })
            .unwrap();
        runtime
            .persist_job(&JobValue {
                id: 9_000_000_003,
                name: "third".to_string(),
                status: JobStatus::Complete,
                progress: 100,
                stage: "finished".to_string(),
                result: Some("done".to_string()),
                on_complete: None,
                created_at: 1000,
                updated_at: i64::MAX - 3,
            })
            .unwrap();

        let all = response_text(&runtime.job_list_response("/jobs")).unwrap();
        let limited = response_text(&runtime.job_list_response("/jobs?limit=2")).unwrap();
        let running = response_text(&runtime.job_list_response("/jobs?status=running")).unwrap();

        assert!(all.contains(r#""id":9000000003"#));
        assert!(all.contains(r#""id":9000000002"#));
        assert!(all.contains(r#""id":9000000001"#));
        assert!(all.find(r#""id":9000000001"#) < all.find(r#""id":9000000002"#));
        assert!(all.find(r#""id":9000000002"#) < all.find(r#""id":9000000003"#));
        assert!(limited.contains(r#""id":9000000001"#));
        assert!(limited.contains(r#""id":9000000002"#));
        assert!(!limited.contains(r#""id":9000000003"#));
        assert!(running.contains(r#""id":9000000002"#));
        assert!(!running.contains(r#""id":9000000001"#));
        let _ = fs::remove_file(job_store_path(9_000_000_001));
        let _ = fs::remove_file(job_store_path(9_000_000_002));
        let _ = fs::remove_file(job_store_path(9_000_000_003));
    }

    #[test]
    fn job_list_response_rejects_unknown_status_filter() {
        let _guard = job_store_test_lock();
        let mut parser = Parser::new("fn main() {}").unwrap();
        let program = parser.parse_program().unwrap();
        let mut runtime = Runtime::new(&program);

        let response = runtime.job_list_response("/jobs?status=stale");

        assert_eq!(response.status, 400);
        assert_eq!(response.content_type, "application/json");
        assert_eq!(
            response_text(&response).unwrap(),
            r#"{"error":"unknown job status `stale`"}"#
        );
    }

    #[test]
    fn job_summary_response_reports_status_counts() {
        let _guard = job_store_test_lock();
        for id in 9_000_000_101..=9_000_000_105 {
            let _ = fs::remove_file(job_store_path(id));
        }
        let mut parser = Parser::new("fn main() {}").unwrap();
        let program = parser.parse_program().unwrap();
        let mut runtime = Runtime::new(&program);
        for (id, status) in [
            (9_000_000_101, JobStatus::Pending),
            (9_000_000_102, JobStatus::Running),
            (9_000_000_103, JobStatus::Complete),
            (9_000_000_104, JobStatus::Failed),
            (9_000_000_105, JobStatus::Canceled),
        ] {
            runtime
                .persist_job(&JobValue {
                    id,
                    name: "summary".to_string(),
                    status,
                    progress: 0,
                    stage: "queued".to_string(),
                    result: None,
                    on_complete: None,
                    created_at: 1000,
                    updated_at: 1000,
                })
                .unwrap();
        }

        let summary = response_text(&runtime.job_summary_response()).unwrap();

        assert!(summary.contains(r#""total":"#));
        assert!(extract_json_number_field(&summary, "pending").unwrap() >= 1);
        assert!(extract_json_number_field(&summary, "running").unwrap() >= 1);
        assert!(extract_json_number_field(&summary, "complete").unwrap() >= 1);
        assert!(extract_json_number_field(&summary, "failed").unwrap() >= 1);
        assert!(extract_json_number_field(&summary, "canceled").unwrap() >= 1);
        assert!(extract_json_number_field(&summary, "total").unwrap() >= 5);

        let source = include_str!("../../../examples/operational-routes.oox");
        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        let mut source_runtime = Runtime::new(&program);
        source_runtime.call_depth = 1;
        source_runtime.call_stack.push("main".to_string());
        source_runtime.execution_steps = source_runtime.max_execution_steps;
        source_runtime.execution_started_at = Instant::now() - Duration::from_secs(60);
        let bytecode = compiler_bytecode_for_host(source).unwrap();
        let mut vm = BytecodeVm::parse(&bytecode, HashMap::new()).unwrap();
        for handler in ["operationalHealth", "operationalJobSummary"] {
            let response = source_runtime
                .route_response(
                    handler,
                    "GET".to_string(),
                    "/".to_string(),
                    String::new(),
                    HashMap::new(),
                )
                .unwrap();
            let BytecodeValue::Response(compiled) = vm.call(handler, Vec::new()).unwrap() else {
                panic!("operational route did not return Response");
            };
            assert_eq!(compiled.status, response.status);
            assert_eq!(compiled.content_type, response.content_type);
            let body = response_text(&response).unwrap();
            assert_eq!(source_runtime.call_depth, 1);
            assert_eq!(source_runtime.call_stack, vec!["main"]);
            assert_eq!(compiled.body, body);
            if handler == "operationalJobSummary" {
                assert_eq!(body, summary);
            } else {
                let health: JsonValue = serde_json::from_str(&body).unwrap();
                assert_eq!(health["status"], "ok");
                assert_eq!(health["service"], "objective-oxide");
            }
        }
        for id in 9_000_000_101..=9_000_000_105 {
            let _ = fs::remove_file(job_store_path(id));
        }
    }

    #[test]
    fn job_event_response_streams_persisted_progress_state() {
        let _guard = job_store_test_lock();
        let _ = fs::remove_file(job_store_path(1402));
        let mut parser = Parser::new("fn main() {}").unwrap();
        let program = parser.parse_program().unwrap();
        let mut options = RuntimeOptions::default();
        options
            .settings
            .insert("jobs.stream_timeout_ms".to_string(), "12000".to_string());
        options
            .settings
            .insert("jobs.stream_heartbeat_ms".to_string(), "750".to_string());
        let mut runtime = Runtime::with_options(&program, options);
        runtime
            .persist_job(&JobValue {
                id: 1402,
                name: "image-generation".to_string(),
                status: JobStatus::Complete,
                progress: 100,
                stage: "finished".to_string(),
                result: Some("data:image/png;base64,abc".to_string()),
                on_complete: None,
                created_at: 1000,
                updated_at: 1000,
            })
            .unwrap();

        let response = runtime.job_event_response("/jobs/1402/events");

        assert_eq!(response.status, 200);
        assert_eq!(response.content_type, "application/x-ndjson; charset=utf-8");
        assert_eq!(response_body_len(&response), 0);
        match response.body {
            ResponseBody::JobEventStream(stream) => {
                assert_eq!(stream.id, 1402);
                assert_eq!(stream.timeout_ms, 12000);
                assert_eq!(stream.heartbeat_ms, 750);
            }
            other => panic!("expected job event stream, got {other:?}"),
        }
        let _ = fs::remove_file(job_store_path(1402));
    }

    #[test]
    fn request_error_responses_are_controlled_json() {
        let bad_request = request_error_response("malformed request line");
        assert_eq!(bad_request.status, 400);
        assert_eq!(bad_request.content_type, "application/json");
        assert_eq!(
            response_text(&bad_request).unwrap(),
            r#"{"error":"malformed request line"}"#
        );

        let too_large = request_error_response("request body too large");
        assert_eq!(too_large.status, 413);
        assert_eq!(
            response_text(&too_large).unwrap(),
            r#"{"error":"request body too large"}"#
        );
        assert_eq!(status_text(413), "Payload Too Large");
    }

    #[test]
    fn request_logs_are_structured_json() {
        assert_eq!(
            structured_request_log("GET", "/health", 200, 56),
            r#"{"event":"http_request","method":"GET","path":"/health","status":200,"bytes":56}"#
        );
        assert_eq!(
            structured_request_log("POST", "/ask?prompt=\"hi\"&token=secret-value", 500, 9),
            r#"{"event":"http_request","method":"POST","path":"/ask","status":500,"bytes":9}"#
        );
    }

    #[test]
    fn numeric_settings_use_positive_overrides() {
        let mut settings = HashMap::new();
        assert_eq!(setting_usize(&settings, "limit", 10), 10);

        settings.insert("limit".to_string(), "25".to_string());
        assert_eq!(setting_usize(&settings, "limit", 10), 25);

        settings.insert("limit".to_string(), "0".to_string());
        assert_eq!(setting_usize(&settings, "limit", 10), 10);

        settings.insert("limit".to_string(), "bad".to_string());
        assert_eq!(setting_usize(&settings, "limit", 10), 10);
    }

    #[test]
    fn request_rate_limits_are_windowed_and_memory_bounded() {
        let mut parser = Parser::new("fn main() {}").unwrap();
        let program = parser.parse_program().unwrap();
        let mut options = RuntimeOptions::default();
        options
            .settings
            .insert("server.rate_limit_requests".to_string(), "2".to_string());
        options
            .settings
            .insert("server.rate_limit_window_ms".to_string(), "100".to_string());
        options
            .settings
            .insert("server.rate_limit_buckets".to_string(), "1".to_string());
        let mut runtime = Runtime::with_options(&program, options);

        assert!(runtime.allow_request_from("203.0.113.1", 1_000));
        assert!(runtime.allow_request_from("203.0.113.1", 1_001));
        assert!(!runtime.allow_request_from("203.0.113.1", 1_002));
        assert!(!runtime.allow_request_from("203.0.113.2", 1_002));
        assert!(runtime.allow_request_from("203.0.113.2", 1_100));
        assert!(runtime.allow_request_from("203.0.113.2", 1_101));
        assert!(!runtime.allow_request_from("203.0.113.2", 1_102));
    }

    #[test]
    fn server_timeouts_use_configured_positive_values() {
        let mut parser = Parser::new("fn main() {}").unwrap();
        let program = parser.parse_program().unwrap();
        let mut options = RuntimeOptions::default();
        options
            .settings
            .insert("server.read_timeout_ms".to_string(), "2500".to_string());
        options
            .settings
            .insert("server.write_timeout_ms".to_string(), "4500".to_string());
        let runtime = Runtime::with_options(&program, options);

        assert_eq!(runtime.server_read_timeout_ms(), 2500);
        assert_eq!(runtime.server_write_timeout_ms(), 4500);
    }

    #[test]
    fn startup_model_names_can_select_specific_or_all_models() {
        let settings = HashMap::from([
            (
                "model.fast".to_string(),
                "ollama://llama3.2:latest".to_string(),
            ),
            (
                "model.embed".to_string(),
                "embedding://ollama/embed".to_string(),
            ),
            ("model.fast.digest".to_string(), "a".repeat(64)),
            ("other".to_string(), "ignored".to_string()),
        ]);

        assert_eq!(
            startup_model_names("embed, fast, embed", &settings),
            vec!["embed".to_string(), "fast".to_string()]
        );
        assert_eq!(
            startup_model_names("all", &settings),
            vec!["embed".to_string(), "fast".to_string()]
        );
        assert!(startup_model_names("false", &settings).is_empty());
    }

    #[test]
    fn ollama_model_list_matches_default_latest_tag() {
        let body = format!(
            r#"{{"models":[{{"name":"nomic-embed-text:latest","digest":"{}"}}]}}"#,
            "a".repeat(64)
        );

        assert!(
            ollama_model_digest_from_list(&body, "nomic-embed-text")
                .unwrap()
                .is_some()
        );
        assert!(
            ollama_model_digest_from_list(&body, "nomic-embed-text:latest")
                .unwrap()
                .is_some()
        );
        assert!(
            ollama_model_digest_from_list(&body, "llava:13b")
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn reads_form_value() {
        assert_eq!(
            form_value("prompt=Objective+Oxide%21&other=no", "prompt"),
            Some("Objective Oxide!".to_string())
        );
    }

    #[test]
    fn reads_query_parameters() {
        assert_eq!(
            query_param("/notes?pa%67e=2&filter=recent+posts", "page"),
            Some("2".to_string())
        );
        assert_eq!(
            query_param("/notes?filter=recent+posts", "filter"),
            Some("recent posts".to_string())
        );
        assert_eq!(query_param("/notes?page=2", "missing"), None);
    }

    #[test]
    fn route_parameters_require_valid_bounded_segments() {
        assert_eq!(
            route_params("/articles/:slug", "/articles/objective%20oxide"),
            Some(HashMap::from([(
                "slug".to_string(),
                "objective oxide".to_string(),
            )]))
        );
        assert_eq!(route_params("/articles/:slug", "/articles/"), None);
        assert_eq!(route_params("/articles/:slug", "/articles/a/extra"), None);
        assert_eq!(route_params("/articles/:bad-name", "/articles/item"), None);
        assert_eq!(route_params("/pairs/:id/:id", "/pairs/1/2"), None);
    }

    #[test]
    fn decodes_base64_media_data() {
        assert_eq!(decode_base64("aGVsbG8=").unwrap(), b"hello");
        assert_eq!(
            decode_base64("data:text/plain;base64,aGVsbG8=").unwrap(),
            b"hello"
        );
    }

    #[test]
    fn media_paths_must_stay_under_media_root() {
        assert!(require_media_path("media/uploads/latest.png").is_ok());
        assert_eq!(
            require_media_path("uploads/latest.png")
                .unwrap_err()
                .message,
            "media paths must stay under `media/`"
        );
        assert_eq!(
            require_media_path("media/../secret.txt")
                .unwrap_err()
                .message,
            "media paths cannot contain `..`"
        );
    }

    #[test]
    fn media_data_urls_are_validated() {
        assert!(require_allowed_data_url("data:image/png;base64,aGVsbG8=").is_ok());
        assert!(require_allowed_data_url("data:audio/wav;base64,aGVsbG8=").is_ok());
        assert!(require_allowed_data_url("data:video/mp4;base64,aGVsbG8=").is_ok());
        assert_eq!(
            require_allowed_data_url("data:application/x-sh;base64,aGVsbG8=")
                .unwrap_err()
                .message,
            "unsupported media MIME `application/x-sh`"
        );
        assert_eq!(
            require_allowed_data_url("data:image/png,aGVsbG8=")
                .unwrap_err()
                .message,
            "media data URL must be base64 encoded"
        );
    }

    #[test]
    fn generated_image_result_includes_data_url_path_and_served_url() {
        let result = generated_image_result(Path::new("media/generated/test.png"), b"hello");

        assert!(result.contains(r#""dataUrl":"data:image/png;base64,aGVsbG8=""#));
        assert!(result.contains(r#""path":"media/generated/test.png""#));
        assert!(result.contains(r#""url":"/media/generated/test.png""#));
        assert!(result.contains(r#""mime":"image/png""#));
    }

    #[test]
    fn job_events_compact_generated_image_results_to_served_urls() {
        let result = generated_image_result(Path::new("media/generated/test.png"), b"hello");
        let compact = compact_job_event_result(&result);

        assert_eq!(
            compact,
            r#"{"url":"/media/generated/test.png","path":"media/generated/test.png","mime":"image/png"}"#
        );
        assert!(!compact.contains("data:image"));
    }

    #[test]
    fn media_response_serves_files_from_media_root_only() {
        let path = Path::new("media/generated/runtime-test.txt");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, b"ok").unwrap();

        let response = media_response("/media/generated/runtime-test.txt");
        let rejected = media_response("/media/../secret.txt");

        assert_eq!(response.status, 200);
        assert_eq!(response.content_type, "text/plain");
        assert_eq!(response.body, ResponseBody::Binary(b"ok".to_vec()));
        assert_eq!(rejected.status, 403);

        let _ = fs::remove_file(path);
    }

    #[test]
    fn encodes_base64_media_data() {
        assert_eq!(encode_base64(b"hello"), "aGVsbG8=");
        assert_eq!(encode_base64(b"Objective Oxide"), "T2JqZWN0aXZlIE94aWRl");
    }

    #[test]
    fn detects_media_mime_types() {
        assert_eq!(media_mime_type("image.png"), "image/png");
        assert_eq!(media_mime_type("clip.mp4"), "video/mp4");
        assert_eq!(media_mime_type("audio.wav"), "audio/wav");
        assert_eq!(media_mime_type("unknown.bin"), "application/octet-stream");
    }

    #[test]
    fn builds_ollama_image_body() {
        let body = ollama_generate_body("llava:13b", "describe", Some("abc123"), true);
        assert!(body.contains(r#""model":"llava:13b""#));
        assert!(body.contains(r#""prompt":"describe""#));
        assert!(body.contains(r#""stream":true"#));
        assert!(body.contains(r#""images":["abc123"]"#));
    }

    #[test]
    fn builds_ollama_embedding_body() {
        let body = ollama_embedding_body("nomic-embed-text", "objective oxide");
        assert_eq!(
            body,
            r#"{"model":"nomic-embed-text","prompt":"objective oxide"}"#
        );
    }

    #[test]
    fn extracts_json_array_field() {
        let json = r#"{"model":"embed","embedding":[0.1,-2,3],"done":true}"#;
        assert_eq!(
            extract_json_array_field(json, "embedding"),
            Some("[0.1,-2,3]".to_string())
        );
    }

    #[test]
    fn builds_model_cache_key_from_endpoint_and_name() {
        assert_eq!(
            model_cache_key("127.0.0.1:11434", "nomic-embed-text", None),
            "127.0.0.1:11434/nomic-embed-text"
        );
        assert_eq!(
            model_cache_key("127.0.0.1:11434", "nomic-embed-text", Some("a"),),
            "127.0.0.1:11434/nomic-embed-text@a"
        );
    }

    #[test]
    fn model_require_resolution_accepts_declared_names_and_direct_dependencies() {
        let source = r#"
            fn main() {}
        "#;
        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        let mut options = RuntimeOptions::default();
        options.settings.insert(
            "model.fast".to_string(),
            "ollama://llama3.2:latest".to_string(),
        );
        let runtime = Runtime::with_options(&program, options);

        assert_eq!(
            runtime.resolve_model_dependency("fast").unwrap(),
            ("ollama://llama3.2:latest".to_string(), None)
        );
        assert_eq!(
            runtime
                .resolve_model_dependency("ollama://llava:13b")
                .unwrap(),
            ("ollama://llava:13b".to_string(), None)
        );
        assert!(runtime.resolve_model_dependency("missing").is_err());
    }

    #[test]
    fn model_digest_settings_and_ollama_tags_are_validated() {
        let source = r#"
            fn main() {}
        "#;
        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        let digest = "A".repeat(64);
        let mut options = RuntimeOptions::default();
        options
            .settings
            .insert("model.fast.digest".to_string(), digest.clone());
        let runtime = Runtime::with_options(&program, options);

        assert_eq!(
            runtime.model_expected_digest("fast").unwrap(),
            Some("a".repeat(64))
        );
        assert!(runtime.model_expected_digest("missing").unwrap().is_none());
        assert!(normalize_model_digest("not-a-digest").is_err());

        let body = format!(
            r#"{{"models":[{{"name":"nomic-embed-text:latest","digest":"{}"}}]}}"#,
            "b".repeat(64)
        );
        assert_eq!(
            ollama_model_digest_from_list(&body, "nomic-embed-text").unwrap(),
            Some("b".repeat(64))
        );
        assert!(ollama_model_digest_from_list("{", "nomic-embed-text").is_err());
    }

    #[test]
    fn model_job_results_are_structured_json() {
        let text_model = LocalModelValue {
            provider: LocalModelProvider::Ollama,
            model: "fast".to_string(),
            endpoint: "127.0.0.1:11434".to_string(),
        };
        let embed_model = EmbeddingModelValue {
            provider: EmbeddingModelProvider::Ollama,
            model: "embed".to_string(),
            endpoint: "127.0.0.1:11434".to_string(),
        };

        assert_eq!(
            text_job_result(&text_model, "done"),
            r#"{"text":"done","model":"fast","backend":"ollama-text"}"#
        );
        assert_eq!(
            embedding_job_result(&embed_model, "[0.1,2]"),
            r#"{"embedding":[0.1,2],"model":"embed","backend":"ollama-embedding"}"#
        );
    }

    #[test]
    fn compiler_typechecks_text_and_embedding_jobs() {
        let source = r#"
            fn main() {
                let textModel = Model.require("fast");
                let textJob = [textModel completeJob: "hello"];
                println([textJob status]);

                let embedModel = EmbeddingModel.require("embed");
                let embedJob = [embedModel embedJob: "hello"];
                println([embedJob status]);
            }
        "#;

        assert!(compiler_typecheck_for_host(source).is_ok());
    }

    #[test]
    fn compiler_typechecks_typed_message_return() {
        let source = r#"
            class Scanner {
                var name: String;

                init name: String {
                    self.name = name;
                }

                msg scan source: &String -> String {
                    return "scanned";
                }
            }

            fn main() {
                let scanner = Scanner name: "compiler";
                let scanned = [scanner scan: "source"];
                println(scanned);
            }
        "#;

        assert!(compiler_typecheck_for_host(source).is_ok());
    }

    #[test]
    fn compiler_entrypoint_typechecks() {
        compiler_typecheck_for_host(include_str!("../../../compiler/ooxc.oox")).unwrap();
    }

    #[test]
    fn strips_data_url_prefix() {
        assert_eq!(
            strip_data_url_prefix("data:image/png;base64,abc123"),
            "abc123"
        );
    }

    #[test]
    fn native_image_generation_reports_missing_backend() {
        let mut runtime = Runtime {
            functions: HashMap::new(),
            classes: HashMap::new(),
            output: Vec::new(),
            output_bytes: 0,
            options: RuntimeOptions::default(),
            call_depth: 0,
            max_call_depth: MAX_SOURCE_CALL_DEPTH,
            call_stack: Vec::new(),
            execution_steps: 0,
            max_execution_steps: MAX_SOURCE_STEPS,
            execution_started_at: Instant::now(),
            max_execution_duration: Duration::from_millis(MAX_RUNTIME_EXECUTION_MS as u64),
            next_job_id: 1,
            resolved_models: HashSet::new(),
            tools: HashMap::new(),
            services: HashMap::new(),
            jobs: HashMap::new(),
            rate_limit_buckets: HashMap::new(),
            route_cursors: HashMap::new(),
            server_metrics: ServerMetrics::new(),
        };
        let model = ImageModelValue {
            provider: ImageModelProvider::Native,
            model: "native".to_string(),
        };
        let error = runtime
            .generate_image(&model, "objective oxide")
            .unwrap_err();
        assert!(error.message.contains("backend is not installed"));
    }

    #[test]
    fn onnx_image_backend_readiness_reports_missing_model_directory() {
        let error = onnx_image_backend_ready_for_host("build/missing-onnx-model").unwrap_err();

        assert!(error.contains("model directory is missing"));
    }

    #[test]
    fn image_generation_returns_typed_missing_backend_response() {
        let source = r#"
            fn main() {
                let model = ImageModel.native();
                println([model generate: "objective oxide"]);
            }
        "#;
        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        let mut runtime = Runtime::new(&program);

        runtime.run_main().unwrap();
        let output = runtime.take_output();
        assert_eq!(output.len(), 1);
        assert!(output[0].contains(r#""backend":"native-image""#));
        assert!(output[0].contains(r#""status":"missing""#));
    }

    #[test]
    fn rejects_unknown_model_dependency_scheme() {
        let mut runtime = Runtime {
            functions: HashMap::new(),
            classes: HashMap::new(),
            output: Vec::new(),
            output_bytes: 0,
            options: RuntimeOptions::default(),
            call_depth: 0,
            max_call_depth: MAX_SOURCE_CALL_DEPTH,
            call_stack: Vec::new(),
            execution_steps: 0,
            max_execution_steps: MAX_SOURCE_STEPS,
            execution_started_at: Instant::now(),
            max_execution_duration: Duration::from_millis(MAX_RUNTIME_EXECUTION_MS as u64),
            next_job_id: 1,
            resolved_models: HashSet::new(),
            tools: HashMap::new(),
            services: HashMap::new(),
            jobs: HashMap::new(),
            rate_limit_buckets: HashMap::new(),
            route_cursors: HashMap::new(),
            server_metrics: ServerMetrics::new(),
        };

        let error = runtime
            .require_model("file://model.gguf", None)
            .unwrap_err();
        assert!(error.message.contains("unsupported model dependency"));
    }

    #[test]
    fn token_buffer_preserves_order_and_rewinds_in_source_runtime() {
        let source = r#"
            fn main() {
                let tokens = TokenBuffer.new();
                [tokens append: "alpha"];
                [tokens append: "beta"];
                println([tokens next]);
                [tokens reset];
                println([tokens next]);
                println([tokens count]);
            }
        "#;
        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        let mut runtime = Runtime::new(&program);
        runtime.run_main().unwrap();
        assert_eq!(runtime.take_output(), vec!["alpha", "alpha", "2"]);
    }

    #[test]
    fn token_buffer_enforces_a_byte_budget_including_join_separators() {
        let mut buffer = TokenBufferValue {
            tokens: Vec::new(),
            cursor: 0,
            bytes: 0,
        };
        append_token_buffer_token(&mut buffer, "ab".to_string()).unwrap();
        append_token_buffer_token(&mut buffer, "cd".to_string()).unwrap();
        assert_eq!(buffer.bytes, 5);
        assert_eq!(buffer.tokens.join("\n"), "ab\ncd");

        let mut full = TokenBufferValue {
            tokens: vec!["x".repeat(MAX_TOKEN_BUFFER_BYTES)],
            cursor: 0,
            bytes: MAX_TOKEN_BUFFER_BYTES,
        };
        assert_eq!(
            append_token_buffer_token(&mut full, "y".to_string()).unwrap_err(),
            format!("token buffer budget exceeded (max {MAX_TOKEN_BUFFER_BYTES} bytes)")
        );
    }

    #[test]
    fn token_buffer_runs_in_bytecode_vm() {
        let bytecode = r#"
fn main
call TokenBuffer.new 0
store_local tokens
push_string "alpha"
send_local tokens append: 1
pop
push_string "beta"
send_local tokens append: 1
pop
load_local tokens
send next 0
call println 1
pop
load_local tokens
send reset 0
pop
load_local tokens
send next 0
call println 1
pop
load_local tokens
send count 0
call println 1
pop
load_local tokens
send text 0
call println 1
pop
end
"#;
        assert_eq!(
            execute_bytecode_for_host(bytecode).unwrap(),
            vec!["alpha", "alpha", "2", "alphabeta"]
        );
    }

    #[test]
    fn source_cursor_runs_in_bytecode_vm() {
        let bytecode = r#"
fn main
push_string "ox"
call SourceCursor.new 1
store_local cursor
load_local cursor
send peek 0
call println 1
pop
load_local cursor
send next 0
call println 1
pop
load_local cursor
send next 0
call println 1
pop
load_local cursor
send isEmpty 0
call println 1
pop
end
"#;
        assert_eq!(
            execute_bytecode_for_host(bytecode).unwrap(),
            vec!["o", "o", "x", "true"]
        );
    }

    #[test]
    fn token_cursor_runs_in_bytecode_vm() {
        let bytecode = r#"
fn main
push_string "fn\nident main\nlparen\nident outer\nlparen\nident inner\nrparen\nrparen\nsemicolon"
call TokenCursor.new 1
store_local cursor
load_local cursor
send peek 0
call println 1
pop
load_local cursor
send next 0
call println 1
pop
load_local cursor
send next 0
call println 1
pop
load_local cursor
send callTokens 0
call println 1
pop
load_local cursor
send peek 0
call println 1
pop
load_local cursor
send isEmpty 0
call println 1
pop
end
"#;
        assert_eq!(
            execute_bytecode_for_host(bytecode).unwrap(),
            vec![
                "fn",
                "fn",
                "ident main",
                "lparen\nident outer\nlparen\nident inner\nrparen\nrparen",
                "lparen",
                "false"
            ]
        );
    }

    #[test]
    fn while_false_skips_body_and_lowers_to_bytecode_loop() {
        let source = r#"
            fn main() {
                while false {
                    println("unreachable");
                }
                println("done");
            }
        "#;
        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        let mut runtime = Runtime::new(&program);
        runtime.run_main().unwrap();
        assert_eq!(runtime.take_output(), vec!["done"]);

        let bytecode = compiler_bytecode_summary(&program);
        assert!(bytecode.contains("label while_"));
        assert!(bytecode.contains("jump_if_false end_while_"));
    }
}
