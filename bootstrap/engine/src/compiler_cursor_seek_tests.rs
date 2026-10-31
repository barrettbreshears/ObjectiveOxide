use super::*;

// Isolate historical scan optimizations from the newer bulk cursor adapter.
// Current production scans are compared against these frozen methods below.
pub(super) fn historical_scans(source: &str) -> String {
    let methods: std::collections::BTreeMap<String,String>=serde_json::from_str(include_str!("compiler_cursor_seek_reference.json")).unwrap();
    let mut reference=source.to_owned();
    for (signature,method) in methods {
        let start=reference.find(&format!("    msg {signature}")).unwrap();
        let end=start+reference[start+1..].find("\n    msg ").unwrap()+1;
        reference.replace_range(start..end,&method);
    }
    reference
}

#[test]
fn compiler_cursor_seek_preserves_frozen_scans_and_positions() {
    thread::Builder::new().stack_size(64*1024*1024).spawn(|| {
        let source=include_str!("../../../compiler/ooxc.oox");
        let reference=historical_scans(source);
        let mut vms=Vec::new();let mut objects=Vec::new();
        for text in [reference.as_str(),source] {
            let mut program=Parser::new(text).unwrap().parse_program().unwrap();
            program.items.extend(Parser::new("fn seekTestCursor(rows: &String) -> TokenCursor {return TokenCursor.new(rows);}").unwrap().parse_program().unwrap().items);
            let mut vm=BytecodeVm::parse(&compiler_bytecode_summary(&program),HashMap::new()).unwrap();
            objects.push(vm.construct_bytecode_object("OxCompiler",vec![BytecodeValue::String("oox-ir".into())]).unwrap());vms.push(vm);
        }
        let mut fixtures=vec![String::new(),"\n\n\r\n".into(),"ident class\nclass\nident C\nlbrace\nvar\nident a\ncolon\nident Number\nsemicolon\nmsg\nident get\nlbrace\nrbrace\nrbrace\nprotocol\nident P\nlbrace\nrbrace\nfn\nident main\nlbrace\nrbrace\n".into(),"rbrace\nident x\nlbrace\nlbrace\nrbrace\nrbrace\nlast\n".into(),"class\nclass\nfn\nfn\nmsg\nmsg\nprotocol\nprotocol\n\0\n雪\n".into()];
        for n in [0,1,31,512,4097] {fixtures.push(format!("{}class\nident C\nlbrace\n{}var\nident a\ncolon\nident Number\nsemicolon\nrbrace\nfn\nident done\n", "ident noise\n".repeat(n), "ident ignored\n".repeat(n)));}
        let original=fixtures.clone();fixtures.extend(original.into_iter().map(|s|s.replace('\n',"\r\n")));
        let mut observations=0;let mut costs=[0usize,0usize];
        for generation in 0..2 {for rows in &fixtures {
            for selector in ["collectKnownTypes:","collectKnownProtocols:","bytecodeCollectNames:","bytecodeClassNamesFor:","bytecodeClassMessageNamesFor:","skipBlock:","bytecodeSkipLibraryScope:","argumentFieldTypeUncached:field:source:","argumentFieldPosition:field:source:"] {
                let mut snapshots=Vec::new();
                for side in 0..2 {
                    let vm=&mut vms[side];vm.instruction_steps=0;vm.execution_started_at=Instant::now();let object=objects[side].clone();
                    vm.set_bytecode_object_field(object.clone(),"bytecodeBlockError",BytecodeValue::String(String::new())).unwrap();
                    let cursor=vm.call("seekTestCursor",vec![BytecodeValue::String(rows.clone())]).unwrap();
                    let args=if selector=="skipBlock:"||selector=="bytecodeSkipLibraryScope:" {vec![cursor.clone()]} else if selector.starts_with("argumentField") {vec![BytecodeValue::String("C".into()),BytecodeValue::String(if generation==0{"a"}else{"missing"}.into()),BytecodeValue::String(rows.clone())]} else {vec![BytecodeValue::String(rows.clone())]};
                    let before=vm.instruction_steps;
                    let result=vm.send_bytecode_message(object.clone(),selector,args);
                    costs[side]+=vm.instruction_steps-before;
                    let mut snapshot=vec![format!("{result:?}"),format_bytecode_value(&vm.send_bytecode_message(cursor,"position",vec![]).unwrap())];
                    for field in ["bytecodeFunctionNames","bytecodeClassNames","bytecodeClassMessageNames","knownTypes","knownProtocols","bytecodeMessageError","bytecodeBlockError","argumentClassTail","argumentPositionDepth","argumentPositionDone"] {
                        snapshot.push(format!("{:?}",vm.bytecode_object_field(object.clone(),field)));
                    }
                    snapshots.push(snapshot);
                }
                assert_eq!(snapshots[0],snapshots[1],"generation={generation} selector={selector} rows={rows:?}");observations+=1;
            }
        }}
        assert!(costs[1]<costs[0],"{costs:?}");
        eprintln!("cursor seek frozen observations={observations} baseline={} current={}",costs[0],costs[1]);
    }).unwrap().join().unwrap();
}
