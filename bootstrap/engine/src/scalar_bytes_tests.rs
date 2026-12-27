use super::*;

#[test]
fn auth_signature_sextet_matches_independent_alphabet_and_previous_scan() {
    let source = include_str!("../../../runtime/auth-signature.oox");
    let start = source.find("    msg sextet ").unwrap();
    let end = source.find("    msg decode ").unwrap();
    let previous = format!("{}{}{}", &source[..start], r#"    msg sextet character: &String -> Number {
        let alphabet = SourceCursor.new("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_");
        let value = 0;
        while true {
            if [alphabet isEmpty] { return Number.subtract(0, 1); }
            if String.equals([alphabet next], character) { return value; }
            value = Number.add(value, 1);
        }
    }
"#, &source[end..]);
    let mut inputs = (0..=255).filter_map(char::from_u32).map(|c| c.to_string()).collect::<Vec<_>>();
    inputs.extend(["", "AA", "-_", "A\0", "é", "雪", "😀", "\u{10ffff}", "Ａ", "\n\r"].map(str::to_owned));
    let alphabet = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut costs = Vec::new();
    for text in [previous.as_str(), source] {
        let program = Parser::new(&format!("{text}\nfn main() {{}} ")).unwrap().parse_program().unwrap();
        typecheck_program(&program).unwrap();
        let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::new()).unwrap();
        let object = vm.construct_bytecode_object("AuthSignature", vec![]).unwrap();
        let mut total = 0;
        for input in &inputs {
            vm.instruction_steps = 0;
            let expected = alphabet.chars().position(|c| c.to_string() == *input).map(|n| n as i64).unwrap_or(-1);
            assert_eq!(vm.send_bytecode_message(object.clone(), "sextet:", vec![BytecodeValue::String(input.clone())]).unwrap(), BytecodeValue::Number(expected), "{input:?}");
            total += vm.instruction_steps;
        }
        costs.push(total);
    }
    assert!(costs[1] < costs[0], "{costs:?}");
    eprintln!("signature alphabet cases={} reference={} candidate={}", inputs.len(), costs[0], costs[1]);
}

#[test]
fn auth_signature_byte_windows_match_integer_division() {
    let source = format!("{}\nfn main() {{}}", include_str!("../../../runtime/auth-signature.oox"));
    let program = Parser::new(&source).unwrap().parse_program().unwrap();
    typecheck_program(&program).unwrap();
    let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::new()).unwrap();
    let object = vm.construct_bytecode_object("AuthSignature", vec![]).unwrap();
    let mut count = 0;
    for unit in [1,4,16,64] {
        for value in 0..256*unit {
            vm.instruction_steps = 0;
            assert_eq!(vm.send_bytecode_message(object.clone(), "byteQuotient:unit:", vec![BytecodeValue::Number(value), BytecodeValue::Number(unit)]).unwrap(), BytecodeValue::Number(value/unit));
            count += 1;
        }
    }
    eprintln!("byte window division comparisons={count}");
}

fn module(instructions: &str) -> String {
    format!("oox-bytecode 1\nmodule bytes.oox\nentry main\nfn main\n{instructions}\nend")
}

fn binary(bytes: &[u8]) -> String {
    let mut result = "call Bytes.empty 0\n".to_string();
    for byte in bytes {
        result.push_str(&format!("push_number {byte}\ncall Bytes.fromByte 1\ncall Bytes.concat 2\n"));
    }
    result
}

fn cases() -> Vec<(String, String)> {
    let mut cases = Vec::new();
    for bytes in [vec![], vec![0], vec![255, 128, 0, 10, 13], (0..=255).collect()] {
        cases.push((module(&format!("{}call Bytes.sha256 1\ncall println 1\npop", binary(&bytes))), format!("{}\n", sha256_bytes(&bytes).unwrap())));
    }
    cases.push((module("push_string \"雪\"\ncall Bytes.fromUtf8 1\npush_number 255\ncall Bytes.fromByte 1\ncall Bytes.concat 2\ncall Bytes.sha256 1\ncall println 1\npop"), format!("{}\n", sha256_bytes(&[233,155,170,255]).unwrap())));
    for (key, payload) in [(vec![], vec![]), (vec![0x0b; 20], b"Hi There".to_vec()), (vec![0, 255, 128], vec![255, 0, 13, 10])] {
        let tag = hmac_sha256_bytes(&key, &payload).unwrap();
        if payload == b"Hi There" {
            assert_eq!(tag.iter().map(|byte| format!("{byte:02x}")).collect::<String>(), "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7");
        }
        let prefix = format!("{}store_local key\n{}store_local payload\n", binary(&key), binary(&payload));
        let body = format!("{prefix}load_local key\nload_local payload\ncall Bytes.hmacSha256 2\nstore_local tag\nload_local tag\ncall Bytes.length 1\ncall println 1\npop\nload_local key\nload_local payload\nload_local tag\ncall Bytes.verifyHmacSha256 3\ncall println 1\npop\nload_local tag\ncall Bytes.sha256 1\ncall println 1\npop\nload_local key\nload_local payload\n{}call Bytes.verifyHmacSha256 3\ncall println 1\npop", binary(&[0;32]));
        cases.push((module(&body), format!("32\ntrue\n{}\nfalse\n", sha256_bytes(&tag).unwrap())));
    }
    for byte in [0, 127, 128, 255] {
        cases.push((module(&format!("push_number {byte}\ncall Bytes.fromByte 1\npush_number 0\ncall Bytes.at 2\ncall println 1\npop")), format!("{byte}\n")));
    }
    for byte in [i64::MIN, -1, 256, i64::MAX] {
        cases.push((module(&format!("push_number {byte}\ncall Bytes.fromByte 1")), "runtime-error\nscalar Bytes.fromByte requires 0..255".into()));
    }
    for (body, error) in [
        ("push_string \"bad\"\ncall Bytes.fromByte 1", "scalar Bytes.fromByte expected Number argument"),
        ("push_string \"bad\"\ncall Bytes.sha256 1", "scalar Bytes.sha256 expected Bytes argument"),
        ("call Bytes.empty 0\npush_number 0\ncall Bytes.at 2", "scalar Bytes.at index out of bounds"),
        ("call Bytes.empty 0\npush_number 1\ncall Bytes.concat 2", "scalar Bytes.concat expected Bytes argument"),
        ("push_number 1\ncall Bytes.empty 0\ncall Bytes.hmacSha256 2", "scalar Bytes.hmacSha256 expected Bytes argument"),
        ("call Bytes.empty 0\ncall Bytes.empty 0\npush_number 1\ncall Bytes.verifyHmacSha256 3", "scalar Bytes.verifyHmacSha256 expected Bytes argument"),
        ("call Bytes.empty 0\ncall Bytes.concat 2", "scalar stack underflow"),
        ("push_number 255\ncall Bytes.fromByte 1\npush_number -1\ncall Bytes.at 2", "scalar Bytes.at index out of bounds"),
    ] {
        cases.push((module(body), format!("runtime-error\n{error}")));
    }
    cases.push((module(&"push_number 1\ncall Bytes.fromByte 1\npop\n".repeat(1025)), "runtime-error\nscalar Bytes record budget exceeded".into()));
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut envelope = crate::imports::load_import_program(&root.join("runtime/auth-envelope.oox")).unwrap();
    envelope.items.retain(|item| !matches!(item, Item::Function(f) if f.name == "main"));
    envelope.items.extend(Parser::new(r#"fn main() {
        let envelope = AuthEnvelope limit: 4096;
        let key = Bytes.fromUtf8("0123456789abcdef0123456789abcdef");
        let payload = Bytes.concat(Bytes.fromByte(0), Bytes.fromByte(255));
        let token = [envelope sign: payload key: key];
        println([envelope verify: token key: key]);
        println(Bytes.sha256([envelope payload]));
        println([envelope verify: String.concat(token, "x") key: key]);
    }"#).unwrap().parse_program().unwrap().items);
    typecheck_program(&envelope).unwrap();
    let summary = compiler_bytecode_summary(&envelope);
    cases.push((format!("oox-bytecode 1\nmodule envelope.oox\n{}", summary.lines().skip(1).collect::<Vec<_>>().join("\n")), format!("true\n{}\nfalse\n", sha256_bytes(&[0,255]).unwrap())));
    cases.push((module("call Bytes.empty 0\ncall println 1\npop"), "<Bytes 0>\n".into()));
    cases.push((module("push_number 255\ncall Bytes.fromByte 1\ncall println 1\npop"), "<Bytes 1>\n".into()));
    cases.push((module("push_string \"雪\"\ncall Bytes.fromUtf8 1\ncall println 1\npop"), "<Bytes 3>\n".into()));
    let mut parsing = String::new();
    let mut expected = String::new();
    for input in ["0", "-0", "+0", "0012", "-42", "+42", "9223372036854775807", "-9223372036854775808", "9223372036854775808", "-9223372036854775809", "", "+", "-", " 1", "1 ", "1.0", "1e2", "雪", "１", "1\0", "000000000000000000000000001"] {
        for fallback in [i64::MIN, -73, i64::MAX] {
            parsing.push_str(&format!("push_string {}\npush_number {fallback}\ncall Number.parseOr 2\ncall println 1\npop\n", serde_json::to_string(input).unwrap()));
            expected.push_str(&format!("{}\n", input.parse::<i64>().unwrap_or(fallback)));
        }
    }
    cases.push((module(&parsing), expected));
    for (body, error) in [
        ("push_number 1\npush_bool true\ncall Number.parseOr 2", "scalar Number.parseOr expected String source"),
        ("push_string \"42\"\npush_bool true\ncall Number.parseOr 2", "scalar Number.parseOr expected Number fallback"),
        ("push_string \"bad\"\npush_bool true\ncall Number.parseOr 2", "scalar Number.parseOr expected Number fallback"),
        ("push_number 1\ncall Number.parseOr 2", "scalar stack underflow"),
        ("call Number.parseOr 2", "scalar stack underflow"),
    ] { cases.push((module(body), format!("runtime-error\n{error}"))); }
    cases.push((module("push_number 42\ncall Result.ok 1\nstore_local r\nload_local r\ncall println 1\npop\nload_local r\nsend isOk 0\ncall println 1\npop\nload_local r\npush_number 9\nsend valueOr: 1\ncall println 1\npop\nload_local r\npush_string \"fallback\"\nsend errorOr: 1\ncall println 1\npop"), "<Result.ok>\ntrue\n42\nfallback\n".into()));
    cases.push((module("push_string \"bad\"\ncall Result.err 1\nstore_local r\nload_local r\ncall println 1\npop\nload_local r\nsend isErr 0\ncall println 1\npop\nload_local r\npush_number 9\nsend valueOr: 1\ncall println 1\npop\nload_local r\npush_string \"fallback\"\nsend errorOr: 1\ncall println 1\npop"), "<Result.err>\ntrue\n9\nbad\n".into()));
    for tag in ["ok", "err"] {
        let code = format!("oox-bytecode 1\nmodule result.oox\nentry main\nfn producer\npush_number 42\ncall Result.{tag} 1\nreturn_value\nend\nfn consumer\ncall producer 0\ntry_unwrap_or_return\ncall Result.ok 1\nreturn_value\nend\nfn main\ncall consumer 0\npush_number 0\nsend {} 1\ncall println 1\npop\nend", if tag == "ok" {"valueOr:"} else {"errorOr:"});
        cases.push((code,"42\n".into()));
    }
    cases.push((module("push_number 42\ntry_unwrap_or_return"),"runtime-error\nscalar try_unwrap_or_return expected Result".into()));
    cases.push((module("call Result.ok 1"),"runtime-error\nscalar stack underflow".into()));
    cases.push((module("push_number 42\ncall Result.ok 1\nsend isOk 1"),"runtime-error\nscalar stack underflow".into()));
    cases.push((module(&format!("push_number 42\n{}", "call Result.ok 1\n".repeat(33))),"runtime-error\nscalar Result nesting budget exceeded".into()));
    cases.push((module("push_number 255\ncall Bytes.fromByte 1\ncall Result.ok 1\npush_number 0\nsend valueOr: 1\ncall println 1\npop"),"<Bytes 1>\n".into()));
    cases.push((module("call Json.object 0\nstore_local j\nload_local j\ncall Result.ok 1\npush_number 0\nsend valueOr: 1\npush_string \"x\"\npush_number 7\nsend setNumber:value: 2\npop\nload_local j\npush_string \"x\"\nsend number: 1\ncall println 1\npop"),"7\n".into()));
    cases.push((module("push_number 1\ncall Result.ok 1\npush_number 2\nsend isOk 1"),"runtime-error\nunsupported scalar Result selector: isOk 1".into()));
    let function_module = |headers: &str, body: &str, main: &str| format!("oox-bytecode 1\nmodule functions.oox\nentry main\nfn target\n{headers}{body}\nend\nfn main\n{main}\nend");
    cases.push((function_module("", "push_number 42\nreturn_value", "push_function target\nstore_local f\nload_local f\ncall println 1\npop\nsend_local f invoke 0\ncall println 1\npop"), "<Function target>\n42\n".into()));
    for selector in ["invoke:with:","invokeBorrowed:with:"] {
        cases.push((function_module("signature {\"parameters\":\"&String\\n&String\",\"result\":\"String\"}\nparam left\nparam right\n", "load_local left\nload_local right\ncall String.concat 2\nreturn_value", &format!("push_function target\npush_string \"left-\"\npush_string \"right\"\nsend {selector} 2\ncall println 1\npop")), "left-right\n".into()));
    }
    for (headers, selector, error) in [
        ("param value\n", "invokeBorrowed:", "scalar Function borrowed invocation requires declared signature"),
        ("signature {\"parameters\":\"String\",\"result\":\"()\"}\nparam value\n", "invokeBorrowed:", "scalar Function borrowed invocation requires borrowed parameters"),
        ("param value\n", "invoke:other:", "unsupported scalar Function selector"),
        ("param value\n", "invoke:with:", "scalar Function invocation arity mismatch"),
    ] { cases.push((function_module(headers,"push_string \"body ran\"\ncall println 1\npop\nreturn_unit",&format!("push_function target\npush_string \"kept\"\nsend {selector} 1")),format!("runtime-error\n{error}"))); }
    cases.push((function_module("", "return_unit", "push_function missing"),"runtime-error\nunknown scalar function: missing".into()));
    cases.push((function_module("", "return_unit", "push_function target\nsend signature 0\ncall println 1\npop"),"\n".into()));
    cases.push((function_module("signature { \"parameters\": \"\", \"result\": \"()\" }\n", "return_unit", "push_function target\nsend signature 0\ncall println 1\npop"),"{\"parameters\":\"\",\"result\":\"()\"}\n".into()));
    cases.push((function_module("signature {\"parameters\":\"&mut Json\",\"result\":\"()\"}\nparam value\n", "load_local value\npush_string \"changed\"\npush_number 42\nsend setNumber:value: 2\npop\nreturn_unit", "call Json.object 0\nstore_local j\npush_function target\nload_local j\nsend invokeBorrowed: 1\npop\nload_local j\npush_string \"changed\"\nsend number: 1\ncall println 1\npop"),"42\n".into()));
    cases.push((function_module("", "push_function target\nsend invoke 0\nreturn_value", "push_function target\nsend invoke 0"),"runtime-error\nscalar call depth exceeded".into()));
    cases
}

fn program(cases: &[(String, String)]) -> Program {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut program = crate::imports::load_import_program(&root.join("runtime/scalar-vm.oox")).unwrap();
    program.items.retain(|item| !matches!(item, Item::Function(f) if f.name == "main"));
    let mut main = "fn main() { let vm = ScalarVm limit: 250000; let selected = Config.get(\"test.case\");".to_string();
    for (index, (module, _)) in cases.iter().enumerate() {
        main.push_str(&format!(" if String.equals(selected, \"{index}\") {{ println([vm execute: {}]); }}", serde_json::to_string(module).unwrap()));
    }
    // Every denial must recover on reuse, including exhausted retained storage.
    main.push_str(&format!(" println([vm execute: {}]); }}", serde_json::to_string(&module("call Bytes.empty 0\ncall Bytes.length 1\ncall println 1\npop")).unwrap()));
    program.items.extend(Parser::new(&main).unwrap().parse_program().unwrap().items);
    typecheck_program(&program).unwrap();
    program
}

#[test]
fn scalar_binary_bytes_reference_and_bytecode_conformance() {
    thread::Builder::new().stack_size(64*1024*1024).spawn(|| {
        let cases = cases();
        let program = program(&cases);
        let artifact = compiler_bytecode_summary(&program);
        for (index, (_, expected)) in cases.iter().enumerate() {
            let settings = HashMap::from([("test.case".into(), index.to_string())]);
            // The AST reference interprets the interpreter; its instrumentation
            // budget is separate from the unchanged child and native limits.
            let mut reference_settings = settings.clone();
            reference_settings.insert("runtime.max_instruction_steps".into(), "200000000".into());
            let mut source = Runtime::with_options(&program, RuntimeOptions { settings: reference_settings, ..RuntimeOptions::default() });
            source.run_main().unwrap();
            assert_eq!(source.output, vec![expected.clone(), "0\n".into()], "case {index}");
            let mut vm = BytecodeVm::parse(&artifact, settings).unwrap();
            vm.call("main", vec![]).unwrap();
            assert_eq!(vm.output, vec![expected.clone(), "0\n".into()], "case {index}");
        }
        eprintln!("binary Bytes cases={} plus reset recovery", cases.len());
    }).unwrap().join().unwrap();
}

#[test]
fn scalar_binary_bytes_native_profiles() {
    thread::Builder::new().stack_size(64*1024*1024).spawn(|| {
        let cases = cases();
        let program = program(&cases);
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let backend = crate::imports::load_import_program(&root.join("runtime/native-c.oox")).unwrap();
        let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&backend), HashMap::new()).unwrap();
        let object = vm.construct_bytecode_object("NativeC", vec![]).unwrap();
        let summary = compiler_bytecode_summary(&program);
        let bytecode = format!("oox-bytecode 1\nmodule scalar-bytes.oox\ncapability configuration\n{}", summary.lines().skip(1).collect::<Vec<_>>().join("\n"));
        let BytecodeValue::String(code) = vm.send_bytecode_message(object, "lower:", vec![BytecodeValue::String(bytecode.clone())]).unwrap() else { panic!("expected generated C"); };
        assert!(code.starts_with("#define _POSIX_C_SOURCE"), "{code}");
        let dir = env::temp_dir().join(format!("oxide-scalar-bytes-{}-{}", std::process::id(), now_epoch_ms()));
        fs::create_dir(&dir).unwrap();
        fs::write(dir.join("test.ooxbc"), bytecode).unwrap();
        let path = dir.join("test.c");
        fs::write(&path, code).unwrap();
        for sanitized in [false, true] {
            let binary = dir.join(if sanitized {"sanitized"} else {"optimized"});
            let mut cc = std::process::Command::new("cc");
            cc.args(["-std=c11", if sanitized {"-O1"} else {"-O2"}]);
            if sanitized { cc.args(["-fsanitize=address,undefined", "-fno-sanitize-recover=all", "-fno-omit-frame-pointer"]); }
            cc.arg(&path).arg("-o").arg(&binary);
            if cfg!(target_os="linux") { cc.arg("-lcrypto"); }
            let built = cc.output().unwrap();
            assert!(built.status.success(), "{}", String::from_utf8_lossy(&built.stderr));
            for (index, (_, expected)) in cases.iter().enumerate() {
                let result = std::process::Command::new(&binary).args(["--config", "test.case", &index.to_string()]).env_clear().env("ASAN_OPTIONS", "symbolize=0").env("UBSAN_OPTIONS", "halt_on_error=1").output().unwrap();
                assert!(result.status.success(), "case {index}: {}", String::from_utf8_lossy(&result.stderr));
                assert!(result.stderr.is_empty(), "{}", String::from_utf8_lossy(&result.stderr));
                assert_eq!(String::from_utf8(result.stdout).unwrap(), format!("{expected}\n0\n\n"));
            }
            eprintln!("scalar Bytes native sanitized={sanitized} cases={} plus reset recovery", cases.len());
        }
        if env::var_os("OOX_RETAIN_SCALAR_BYTES_FIXTURE").is_some() {
            eprintln!("retained scalar Bytes fixture={}", dir.display());
        } else {
            fs::remove_dir_all(dir).unwrap();
        }
    }).unwrap().join().unwrap();
}

#[test]
fn scalar_binary_bytes_storage_admission_is_transactional_and_resets() {
    thread::Builder::new().stack_size(64*1024*1024).spawn(|| {
        let program = program(&[]);
        let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::new()).unwrap();
        let object = vm.construct_bytecode_object("ScalarVm", vec![BytecodeValue::Number(20000)]).unwrap();
        vm.send_bytecode_message(object.clone(), "stackLimits:characters:", vec![BytecodeValue::Number(0), BytecodeValue::Number(65536)]).unwrap();
        vm.send_bytecode_message(object.clone(), "pushBytes:", vec![BytecodeValue::Bytes(Rc::new(vec![255]))]).unwrap();
        for field in ["byteRecords", "byteCharacters"] {
            assert_eq!(vm.bytecode_object_field(object.clone(), field).unwrap(), BytecodeValue::Number(0));
        }
        vm.send_bytecode_message(object.clone(), "stackLimits:characters:", vec![BytecodeValue::Number(1024), BytecodeValue::Number(65536)]).unwrap();
        assert_eq!(vm.send_bytecode_message(object.clone(), "execute:", vec![BytecodeValue::String(module(""))]).unwrap(), BytecodeValue::String("".into()));
        vm.send_bytecode_message(object.clone(), "pushBytes:", vec![BytecodeValue::Bytes(Rc::new(vec![255; 8388608]))]).unwrap();
        assert_eq!(vm.bytecode_object_field(object.clone(), "byteRecords").unwrap(), BytecodeValue::Number(1));
        assert_eq!(vm.bytecode_object_field(object.clone(), "byteCharacters").unwrap(), BytecodeValue::Number(8388608));
        vm.send_bytecode_message(object.clone(), "pushBytes:", vec![BytecodeValue::Bytes(Rc::new(vec![0]))]).unwrap();
        assert_eq!(vm.bytecode_object_field(object.clone(), "error").unwrap(), BytecodeValue::String("scalar Bytes retained byte budget exceeded".into()));
        assert_eq!(vm.bytecode_object_field(object.clone(), "byteRecords").unwrap(), BytecodeValue::Number(1));
        assert_eq!(vm.bytecode_object_field(object.clone(), "byteCharacters").unwrap(), BytecodeValue::Number(8388608));
        assert_eq!(vm.send_bytecode_message(object.clone(), "execute:", vec![BytecodeValue::String(module("call Bytes.empty 0\ncall Bytes.length 1\ncall println 1\npop"))]).unwrap(), BytecodeValue::String("0\n".into()));
        assert_eq!(vm.bytecode_object_field(object.clone(), "byteCharacters").unwrap(), BytecodeValue::Number(0));
        assert_eq!(vm.send_bytecode_message(object.clone(), "execute:", vec![BytecodeValue::String(module(""))]).unwrap(), BytecodeValue::String("".into()));
        vm.send_bytecode_message(object.clone(), "pushBytes:", vec![BytecodeValue::Bytes(Rc::new(vec![255; 8388608]))]).unwrap();
        vm.send_bytecode_message(object.clone(), "push:", vec![BytecodeValue::String(r#"{"kind":"bytes_utf8","value":"a"}"#.into())]).unwrap();
        vm.send_bytecode_message(object.clone(), "call:", vec![BytecodeValue::String("Bytes.concat 2".into())]).unwrap();
        assert_eq!(vm.bytecode_object_field(object.clone(), "error").unwrap(), BytecodeValue::String("scalar Bytes composition byte budget exceeded".into()));
        assert_eq!(vm.bytecode_object_field(object.clone(), "byteRecords").unwrap(), BytecodeValue::Number(1));
        assert_eq!(vm.bytecode_object_field(object, "byteCharacters").unwrap(), BytecodeValue::Number(8388608));
    }).unwrap().join().unwrap();
}

#[test]
fn scalar_cursor_record_index_preserves_interleaved_aliases_and_reduces_work() {
    thread::Builder::new().stack_size(64*1024*1024).spawn(|| {
        let source = include_str!("../../../runtime/scalar-vm.oox");
        let previous = source.replace("var cursors: Json;", "var cursors: String;")
            .replace("self.cursors = Json.object();", "self.cursors = \"\";")
            .replace("[self.cursors setString: Number.toString(self.nextCursor) value: [cursor encode]];", "self.cursors = String.concat(Number.toString(self.nextCursor), String.concat(\"\\n\", String.concat([cursor encode], String.concat(\"\\n\", self.cursors))));")
            .replace("[self.cursors string: Number.toString([reference number: \"id\"])]", "[self lookup: Number.toString([reference number: \"id\"]) records: self.cursors]")
            .replace("[self.cursors setString: id value: [cursor encode]];", "self.cursors = [self replaceRecord: id records: self.cursors value: [cursor encode]];")
            .replace("[self.cursors setString: Number.toString([reference number: \"id\"]) value: [cursor encode]];", "self.cursors = [self replaceRecord: Number.toString([reference number: \"id\"]) records: self.cursors value: [cursor encode]];");
        assert!(!previous.contains("self.cursors setString:"));
        let previous = previous.lines().filter(|line| !line.starts_with("import ")).collect::<Vec<_>>().join("\n");
        let previous_class = Parser::new(&previous).unwrap().parse_program().unwrap().items.into_iter().find(|item| matches!(item, Item::Class(class) if class.name == "ScalarVm")).unwrap();
        let rows = (0..64).map(|n| n.to_string()).collect::<Vec<_>>().join("\n");
        let mut body = format!("push_string {}\ncall TokenCursor.new 1\nstore_local noise\n", serde_json::to_string(&rows).unwrap());
        for index in 0..32 { body.push_str(&format!("push_string \"é😀\"\ncall SourceCursor.new 1\nstore_local c{index}\n")); }
        body.push_str("load_local c0\nstore_local alias\nload_local alias\nsend next 0\ncall println 1\npop\nload_local c0\nsend next 0\ncall println 1\npop\n");
        for index in 0..32 { body.push_str(&format!("load_local c{index}\nsend next 0\npop\nload_local c{index}\nsend peek 0\npop\n")); }
        body.push_str("load_local noise\npush_number 63\nsend tokenAt: 1\ncall println 1\npop");
        let child = module(&body);
        let driver = format!("fn main() {{ let vm = ScalarVm limit: 2000; println([vm execute: {}]); println(vm.nextCursor); }}", serde_json::to_string(&child).unwrap());
        let mut costs = Vec::new();
        for old in [true, false] {
            let mut program = program(&[]);
            program.items.retain(|item| !matches!(item, Item::Function(f) if f.name == "main") && !(old && matches!(item, Item::Class(class) if class.name == "ScalarVm")));
            if old { program.items.push(previous_class.clone()); }
            program.items.extend(Parser::new(&driver).unwrap().parse_program().unwrap().items);
            typecheck_program(&program).unwrap();
            let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::new()).unwrap();
            vm.call("main", vec![]).unwrap();
            assert_eq!(vm.output, ["é\n😀\n63\n", "34"]);
            costs.push(vm.instruction_steps);
        }
        assert!(costs[1] < costs[0], "{costs:?}");
        eprintln!("indexed cursor reference={} candidate={}", costs[0], costs[1]);
    }).unwrap().join().unwrap();
}
