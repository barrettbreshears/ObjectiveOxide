use super::*;

fn local_reads_reference() -> String {
    let mut source = include_str!("../../../compiler/ooxc.oox").to_owned();
    let start = source.find("    msg checkLinkedLocalNames body:").unwrap();
    let end = source[start..].find("    msg bytecodeDebugMetadata").unwrap() + start;
    source.replace_range(start..end, include_str!("compiler_local_reads_reference.txt"));
    source
}

#[test]
fn compiler_local_read_collection_matches_full_frame_scan() {
    let current = Parser::new(include_str!("../../../compiler/ooxc.oox")).unwrap().parse_program().unwrap();
    let reference = Parser::new(&local_reads_reference()).unwrap().parse_program().unwrap();
    let mut actual = BytecodeVm::parse(&compiler_bytecode_summary(&current), HashMap::new()).unwrap();
    let mut expected = BytecodeVm::parse(&compiler_bytecode_summary(&reference), HashMap::new()).unwrap();
    let a = actual.construct_bytecode_object("OxCompiler", vec![BytecodeValue::String("oox-ir".into())]).unwrap();
    let e = expected.construct_bytecode_object("OxCompiler", vec![BytecodeValue::String("oox-ir".into())]).unwrap();
    let mut fixtures = Vec::new();
    for padding in ["", "push_number 0\npop\n", "push_string \"label jump load_local\"\npop\n"] {
        for initial in ["", "param x\n", "param y\n"] {
            for first in ["", "store_local x\n", "store_local y\n", "load_local x\n", "send_local x ping 0\n", "return_unit\n"] {
                for tail in ["store_local x\nload_local x\n", "jump done\nstore_local x\nlabel done\nload_local x\n", "label loop\nload_local x\nstore_local x\njump_if_false loop\n", "jump_if_false right\nstore_local x\njump done\nlabel right\nstore_local y\nlabel done\nload_local x\n", "return_value\nload_local missing\n", "jump nowhere\n", "label same\nlabel same\n"] {
                    fixtures.push(format!("fn main\n{initial}{padding}{first}{padding}{tail}{padding}end\n"));
                }
            }
        }
    }
    for rows in [4095, 4096, 4097] {
        fixtures.push(format!("fn main\n{}end\n", "push_number 0\n".repeat(rows)));
    }
    let many_names = (0..20).map(|index| format!("store_local n{index}\n")).collect::<String>();
    fixtures.push(format!("fn main\n{many_names}label loop\n{}load_local n0\njump_if_false loop\nend\n", "push_number 0\n".repeat(1024)));
    fixtures.extend([
        "msg Box read\nload_local self\nreturn_unit\nend_msg\n".into(),
        "init\nparam x\nload_local x\nend_init\n".into(),
        "fn main\nstore_local x\n\tload_local x\nreturn_unit\nend\n".into(),
        "fn main\n\tload_local x\nstore_local x\nend\n".into(),
        "fn main\n store_local x\nload_local x\nend\n".into(),
        "fn main\n\u{2003}jump nowhere\nend\n".into(),
        "fn main\n\rlabel repeat\nlabel repeat\nend\n".into(),
        "fn main\nload_local missing\n".into(),
        "fn main\nstore_local\nload_local\nend\n".into(),
    ]);
    let mut actual_steps = 0usize;
    let mut expected_steps = 0usize;
    for (index, body) in fixtures.iter().enumerate() {
        actual.instruction_steps = 0;
        expected.instruction_steps = 0;
        let found = actual.send_bytecode_message(a.clone(), "checkLinkedLocalNames:", vec![BytecodeValue::String(body.clone())]).unwrap();
        actual_steps += actual.instruction_steps;
        let wanted = expected.send_bytecode_message(e.clone(), "checkLinkedLocalNames:", vec![BytecodeValue::String(body.clone())]).unwrap();
        expected_steps += expected.instruction_steps;
        assert_eq!(found, wanted, "fixture {index}: {body}");
    }
    eprintln!("local read collection fixtures={} candidate_steps={actual_steps} reference_steps={expected_steps}", fixtures.len());
    assert!(actual_steps < expected_steps, "candidate={actual_steps} reference={expected_steps}");
}
