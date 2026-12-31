use prog64::{
    evaluation::evaluate_statistics,
    instruction::{Instruction, Operation, Source},
    interpreter,
    program::{MAX_INSTRUCTIONS, Program},
};

// programme simple : la même addition répétée 5 fois, résultat dans R0
fn make_program(a: Source, b: Source) -> Program {
    let instr = Instruction {
        operation: Operation::Add,
        destination: 0,
        a,
        b,
    };

    Program::new([instr; MAX_INSTRUCTIONS]).unwrap()
}

#[test]
fn test_program_encoding_and_execution() {
    let prog = make_program(Source::Input(0), Source::Input(1));

    assert!(prog.bits() < (1u64 << 55));

    // aller-retour u64 -> Program
    let decoded = Program::from_bits(prog.bits()).unwrap();

    assert_eq!(decoded, prog);

    // 2 + 3, et ça ne s'accumule pas vu qu'on ne relit jamais R0
    assert_eq!(
        interpreter::execute(&decoded, [2.0, 3.0, 4.0, 5.0]).unwrap(),
        5.0
    );
}

#[test]
fn test_evaluation_reproducibility() {
    let prog = make_program(Source::Input(0), Source::Input(2));

    // deux évaluations avec les mêmes paramètres doivent donner exactement pareil
    let s1 = evaluate_statistics(&prog, 5, 42).unwrap();
    let s2 = evaluate_statistics(&prog, 5, 42).unwrap();

    assert_eq!(s1.episodes, 5);
    assert_eq!(s1.mean_score, s2.mean_score);
    assert_eq!(s1.min_score, s2.min_score);
    assert_eq!(s1.max_score, s2.max_score);
    assert_eq!(s1.standard_deviation, s2.standard_deviation);
    assert_eq!(s1.perfect_episodes, s2.perfect_episodes);

    // puis on vérifie que les stats sont cohérentes entre elles
    assert!(s1.min_score > 0.0 && s1.min_score <= s1.mean_score);
    assert!(s1.mean_score <= s1.max_score && s1.max_score <= 500.0);
    assert!(s1.standard_deviation.is_finite());
    assert!(s1.perfect_episodes <= s1.episodes);
}
