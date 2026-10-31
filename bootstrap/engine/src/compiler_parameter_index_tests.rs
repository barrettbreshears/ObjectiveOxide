use super::*;

#[test]
fn compiler_parameter_index_preserves_precedence_empty_signatures_and_reuse() {
    thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(|| {
        let mut program = crate::imports::load_import_program(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../compiler-message-returns.oox"),
        ).unwrap();
        let reference = r#"class ParameterReference {
            msg parameters receiver: &String selector selector: &String compiler compiler: &OxCompiler -> String {
                let record = String.concat(receiver, String.concat(" ", selector));
                if [compiler hasDeclaredName: record records: compiler.classMessages] {
                    return String.concat("known\n", [compiler classMessageMetadata: record records: compiler.classMessages values: compiler.classMessageParameterTypes]);
                }
                let protocols = TokenCursor.new(compiler.requiredProtocols);
                let messages = TokenCursor.new(compiler.requiredMessages);
                let types = TokenCursor.new(compiler.requiredParameterTypes);
                while [compiler packagePlanHasLine: protocols] {
                    let contract = [protocols next]; let message = [messages next]; let signature = [types next];
                    if String.equals(contract, receiver) {
                        if String.equals(message, selector) { return String.concat("known\n", signature); }
                    }
                }
                return "";
            }
        } fn main() {}"#;
        program.items.extend(Parser::new(reference).unwrap().parse_program().unwrap().items);
        let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::new()).unwrap();
        let compiler = vm.construct_bytecode_object("OxCompiler", vec![BytecodeValue::String("oox-ir".into())]).unwrap();
        let indexed = vm.construct_bytecode_object("NativeMessageReturnCheck", vec![]).unwrap();
        let linear = vm.construct_bytecode_object("ParameterReference", vec![]).unwrap();
        let mut costs = [0, 0];
        for generation in 0..2 {
            let mut records = String::new(); let mut signatures = String::new();
            for i in 0..64 {
                records.push_str(&format!("C{i} take:with:\n"));
                signatures.push_str(&format!("Type{generation}_{i};String;\n"));
            }
            records.push_str("C0 take:with:\nEmpty get\n");
            signatures.push_str("Object;Object;\n\n");
            let protocols = "C0\nP\nP\nEmptyProtocol\n";
            let messages = "take:with:\ntake:\ntake:\nget\n";
            let types = "Object;Object;\n&mut String;\nNumber;\n\n";
            for (name, value) in [
                ("classMessages", records.as_str()), ("classMessageParameterTypes", signatures.as_str()),
                ("requiredProtocols", protocols), ("requiredMessages", messages), ("requiredParameterTypes", types),
            ] { vm.set_bytecode_object_field(compiler.clone(), name, BytecodeValue::String(value.into())).unwrap(); }
            let start = vm.instruction_steps;
            vm.send_bytecode_message(indexed.clone(), "indexParameters:", vec![compiler.clone()]).unwrap();
            costs[0] += vm.instruction_steps - start;
            for i in 0..140 {
                let (receiver, selector) = match i % 10 {
                    0 => ("P".to_string(), "take:"), 1 => ("Empty".to_string(), "get"),
                    2 => ("EmptyProtocol".to_string(), "get"), 3 => ("Missing".to_string(), "take:"),
                    4 => ("C0".to_string(), "take:"), _ => (format!("C{}", i % 64), "take:with:"),
                };
                let args = vec![BytecodeValue::String(receiver), BytecodeValue::String(selector.into()), compiler.clone()];
                let start = vm.instruction_steps;
                let expected = vm.send_bytecode_message(linear.clone(), "parameters:selector:compiler:", args.clone()).unwrap();
                costs[1] += vm.instruction_steps - start;
                let start = vm.instruction_steps;
                let actual = vm.send_bytecode_message(indexed.clone(), "parameters:selector:compiler:", args).unwrap();
                costs[0] += vm.instruction_steps - start;
                assert_eq!(actual, expected, "generation {generation}, query {i}");
                if i % 10 == 1 || i % 10 == 2 { assert_eq!(actual, BytecodeValue::String("known\n".into())); }
            }
        }
        eprintln!("parameter lookup indexed={} reference={} including index construction", costs[0], costs[1]);
        assert!(costs[0] < costs[1]);
    }).unwrap().join().unwrap();
}
