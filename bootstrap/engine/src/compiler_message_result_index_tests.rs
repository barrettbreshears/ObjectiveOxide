use super::*;

#[test]
fn compiler_message_result_index_preserves_precedence_unknowns_and_reuse() {
    thread::Builder::new().stack_size(64*1024*1024).spawn(|| {
        let mut program=crate::imports::load_import_program(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../compiler-message-returns.oox")).unwrap();
        let reference=r#"class ResultReference {
 var context: String;
 msg valueType declared: &String -> String {if String.isEmpty(declared) {return "Unit";} let cursor=SourceCursor.new(declared);let output=TokenBuffer.new();while true {if [cursor isEmpty] {return [output text];}let character=[cursor next];if String.equals(character,"&") {return "";}if String.equals(character,"<") {return [output text];}[output append: character];}}
 msg result receiver: &String selector selector: &String compiler compiler: &OxCompiler -> String {
  let record=String.concat(receiver,String.concat(" ",selector));
  if [compiler hasDeclaredName: record records: compiler.classMessages] {return [self valueType: [compiler classMessageMetadata: record records: compiler.classMessages values: compiler.classMessageReturnTypes]];}
  let protocols=TokenCursor.new(compiler.requiredProtocols);let messages=TokenCursor.new(compiler.requiredMessages);let returns=TokenCursor.new(compiler.requiredReturnTypes);
  while [compiler packagePlanHasLine: protocols] {let contract=[protocols next];let message=[messages next];let result=[returns next];if String.equals(contract,receiver) {if String.equals(message,selector) {return [self valueType: result];}}}
  if String.equals(receiver,"Json") {if String.equals(selector,"has:") {return "Bool";}}
  let known=[compiler hasDeclaredName: receiver records: compiler.bytecodeClassNames];if [compiler hasDeclaredName: receiver records: compiler.knownProtocols] {known=true;}
  if known {if String.isEmpty(compiler.unknownType) {compiler.unknownType=String.concat(self.context,String.concat(" cannot resolve message ",String.concat(receiver,String.concat(".",selector))));}}
  return "";
 }
} fn main() {}"#;
        program.items.extend(Parser::new(reference).unwrap().parse_program().unwrap().items);
        let mut vm=BytecodeVm::parse(&compiler_bytecode_summary(&program),HashMap::new()).unwrap();vm.max_call_depth=256;
        let compiler=vm.construct_bytecode_object("OxCompiler",vec![BytecodeValue::String("oox-ir".into())]).unwrap();let original=vm.construct_bytecode_object("ResultReference",vec![]).unwrap();let indexed=vm.construct_bytecode_object("NativeMessageReturnCheck",vec![]).unwrap();
        for object in [original.clone(),indexed.clone()]{vm.set_bytecode_object_field(object,"context",BytecodeValue::String("message C.value".into())).unwrap();}
        let mut costs=[0,0];let mut observations=0;
        for generation in 0..3 {
            vm.instruction_steps=0;vm.execution_started_at=Instant::now();
            let mut records=String::new();let mut signatures=String::new();let mut returns=String::new();let mut classes=String::new();
            for i in 0..64 {records.push_str(&format!("C{i} take:\n"));signatures.push_str("Number;\n");returns.push_str(["Number","String","Box<Number>","&Number",""][(i+generation)%5]);returns.push('\n');classes.push_str(&format!("C{i}\n"));}
            records.push_str("C0 take:\nEmpty get\nBorrow get\n");signatures.push_str("String;\n\n\n");returns.push_str("Bool\n\n&mut Box\n");classes.push_str("Empty\nBorrow\nJson\n");
            if generation==0 {records.push_str("Json has:\n");signatures.push_str("&String;\n");returns.push_str("Number\n");}
            let mut protocols=String::from("C0\nP\nP\nEmptyP\nBorrowP\n");let mut messages=String::from("take:\ntake:\ntake:\nget\nget\n");let mut types=String::from("Number;\nNumber;\nString;\n\n\n");let mut protocol_returns=String::from("String\nBool\nNumber\n\n&String\n");
            if generation<2 {protocols.push_str("Json\n");messages.push_str("has:\n");types.push_str("&String;\n");protocol_returns.push_str("String\n");}
            for (name,value) in [("classMessages",records),("classMessageParameterTypes",signatures),("classMessageReturnTypes",returns),("bytecodeClassNames",classes),("knownProtocols","P\nEmptyP\nBorrowP\n".into()),("requiredProtocols",protocols),("requiredMessages",messages),("requiredParameterTypes",types),("requiredReturnTypes",protocol_returns)] {vm.set_bytecode_object_field(compiler.clone(),name,BytecodeValue::String(value)).unwrap();}
            let start=vm.instruction_steps;vm.send_bytecode_message(indexed.clone(),"indexParameters:",vec![compiler.clone()]).unwrap();costs[1]+=vm.instruction_steps-start;
            for poison in ["","earlier diagnostic"] {for i in 0..140 {
                let (receiver,selector)=match i%10 {0=>("P".into(),"take:"),1=>("Empty".into(),"get"),2=>("Borrow".into(),"get"),3=>("Json".into(),"has:"),4=>("C0".into(),"missing"),5=>("Missing".into(),"take:"),6=>("EmptyP".into(),"get"),7=>("BorrowP".into(),"get"),_=>(format!("C{}",i%64),"take:")};
                let mut snapshots=Vec::new();for (side,object) in [original.clone(),indexed.clone()].into_iter().enumerate(){vm.set_bytecode_object_field(compiler.clone(),"unknownType",BytecodeValue::String(poison.into())).unwrap();let start=vm.instruction_steps;let result=vm.send_bytecode_message(object,"result:selector:compiler:",vec![BytecodeValue::String(receiver.clone()),BytecodeValue::String(selector.into()),compiler.clone()]).unwrap();costs[side]+=vm.instruction_steps-start;let diagnostic=vm.bytecode_object_field(compiler.clone(),"unknownType").unwrap();snapshots.push((result,diagnostic));}assert_eq!(snapshots[0],snapshots[1],"generation={generation} {receiver}.{selector} poison={poison}");observations+=1;
            }}
        }
        assert!(costs[1]<costs[0],"{costs:?}");eprintln!("message result index observations={observations} reference={} indexed_with_build={}",costs[0],costs[1]);
    }).unwrap().join().unwrap();
}
