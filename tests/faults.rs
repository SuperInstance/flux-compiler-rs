use si_flux_compiler::*;

#[test]
fn quoted_payloads_keep_colons_spaces_and_comment_marks() {
    for text in ["a:b", "hello world", "x;y", "http://z", "a, b", "it's"] {
        let bc = assemble(&format!("TELL \"{text}\" ; note: here")).unwrap();
        assert_eq!(&bc[3..], text.as_bytes(), "{text}");
    }
    assert_eq!(&assemble("go: TELL 'p:q' // c").unwrap()[3..], b"p:q");
}

#[test]
fn a_label_too_far_for_its_field_is_an_error() {
    let filler = format!("TELL \"{}\"\n", "x".repeat(40_000));
    assert!(assemble(&format!("MOVI R0, far\n{filler}far: HALT")).is_err());
    assert!(assemble(&format!("JE far\n{filler}{filler}far: HALT")).is_err());
}

#[test]
fn signs_inside_numbers_are_rejected() {
    for bad in ["MOVI R0, --5", "MOVI R0, 0x-5", "INC R+5", "TELL +5+5"] {
        assert!(assemble(bad).is_err(), "{bad}");
    }
    assert!(assemble("MOVI R0, --9223372036854775808").is_err());
}

#[test]
fn jumps_to_nowhere_do_not_validate() {
    assert!(validate(&assemble("JMP R0, 100\nHALT").unwrap()).is_err());
    assert!(validate(&assemble("JMP R0, -100\nHALT").unwrap()).is_err());
    assert!(validate(&assemble("JE 2\nHALT").unwrap()).is_err());
    let good = "start: JE end\nJNZ R1, start\nCALL R0, end\nend:";
    validate(&assemble(good).unwrap()).unwrap();
}

#[test]
fn a_hand_built_instruction_without_registers_is_an_error_not_a_panic() {
    let inst = parser::Instruction {
        info: lookup_mnemonic("IADD").unwrap(),
        regs: vec![],
        imm: None,
        addr: None,
        data: None,
        line: 1,
        offset: 0,
    };
    assert!(encode_instruction(&inst, &mut Vec::new()).is_err());
}
