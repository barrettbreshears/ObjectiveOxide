use objective_oxide::{execute_bytecode_for_host, validate_bytecode_structure_for_host};

#[test]
fn structure_admission_does_not_execute_instructions() {
    let bytecode = "oox-bytecode 1\nmodule test\nentry main\nfn main\nnot_an_instruction\nend\n";
    assert_eq!(validate_bytecode_structure_for_host(bytecode, true), Ok(()));
    assert!(execute_bytecode_for_host(bytecode).is_err());
}

#[test]
fn library_admission_does_not_relax_executable_entry_requirement() {
    let library = "oox-bytecode 1\nmodule test\nfn helper\nend\n";
    assert_eq!(validate_bytecode_structure_for_host(library, false), Ok(()));
    assert_eq!(
        validate_bytecode_structure_for_host(library, true).unwrap_err(),
        "bytecode has no main entry"
    );
    assert_eq!(
        execute_bytecode_for_host(library).unwrap_err(),
        "bytecode has no main entry"
    );
}

#[test]
fn structure_admission_reuses_metadata_and_declaration_refusals() {
    for bytecode in [
        "oox-bytecode 2\n",
        "oox-bytecode 1\n",
        "oox-bytecode 1\nmodule test\nimport lib\nimport lib\n",
        "oox-bytecode 1\nmodule test\ncapability unknown\n",
        "oox-bytecode 1\nmodule test\nconstant bool invalid\n",
        "oox-bytecode 1\nmodule test\ndebug helper test 0\n",
        "fn helper\n",
        "class Broken\n",
        "class Broken\nmsg read\nend_class\n",
        "fn helper\nparam value\nsignature invalid\nend\n",
    ] {
        assert!(
            validate_bytecode_structure_for_host(bytecode, false).is_err(),
            "{bytecode}"
        );
    }
    assert_eq!(
        validate_bytecode_structure_for_host(
            "oox-bytecode 1\nmodule test\nclass Fixed\nend_class\n",
            false
        ),
        Ok(())
    );
}
