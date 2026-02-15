use std::collections::BTreeSet;

use crate::{
    automata::{dfa, from_regex, nfa, powerset_construction},
    parse::{Document, Parser},
    syntax,
};

#[test]
fn dfa_from_wikipedia_nfa() {
    // Constructs
    // (1 conects to itself on '1')
    //                  '1'
    //                   ↷
    //           '0' ,-> 1 -. '1'
    //             /    /\   \,  e
    // initial -- 0   e |     3 --> 4 -- accepting
    //            \     | '0'/`    /\
    //           e `--> 2 <-´ '0'  |
    //                  \_________/ e
    // From: https://en.wikipedia.org/wiki/Powerset_construction#Example
    let mut nfa = nfa::Nfa::new();
    let state_0 = nfa.initial();
    let state_1 = nfa.add_state();
    let state_2 = nfa.add_state();
    let state_3 = nfa.add_state();
    let state_4 = nfa.add_state();
    nfa.set_accepting(state_4);

    nfa.connect_state_to(state_0, state_1, nfa::Input::Character('0'));
    nfa.connect_state_to(state_1, state_1, nfa::Input::Character('1'));
    nfa.connect_state_to(state_1, state_3, nfa::Input::Character('1'));
    nfa.connect_state_to(state_0, state_2, nfa::Input::Epsilon);
    nfa.connect_state_to(state_2, state_1, nfa::Input::Epsilon);
    nfa.connect_state_to(state_2, state_3, nfa::Input::Character('0'));
    nfa.connect_state_to(state_3, state_2, nfa::Input::Character('0'));
    nfa.connect_state_to(state_2, nfa.accepting(), nfa::Input::Epsilon);
    nfa.connect_state_to(state_3, nfa.accepting(), nfa::Input::Epsilon);

    let mut expected = dfa::Dfa::new();
    let state_0_1_2 = expected.initial();
    let state_1_3 = expected.add_state();
    let state_1_2 = expected.add_state();
    let state_3 = expected.add_state();

    expected.connect_state_to(state_0_1_2, state_1_3, dfa::Input::Character('0'));
    expected.connect_state_to(state_0_1_2, state_1_3, dfa::Input::Character('1'));
    expected.connect_state_to(state_1_3, state_1_2, dfa::Input::Character('0'));
    expected.connect_state_to(state_1_3, state_1_3, dfa::Input::Character('1'));
    expected.connect_state_to(state_1_2, state_3, dfa::Input::Character('0'));
    expected.connect_state_to(state_1_2, state_1_3, dfa::Input::Character('1'));
    expected.connect_state_to(state_3, state_1_2, dfa::Input::Character('0'));

    expected.accepting = BTreeSet::from([state_0_1_2, state_1_3, state_1_2, state_3]);

    let powerset = powerset_construction(&nfa);
    similar_asserts::assert_eq!(powerset, expected);
}

#[test]
fn dfa_execute_matching() {
    let dfa = from_regex(
        syntax::Regex::parse_from(&mut Document::from_str("ab(ab)*|cd"))
            .unwrap()
            .unwrap(),
    );

    assert_eq!(
        dfa.execute(
            [
                dfa::Input::Character('a'),
                dfa::Input::Character('b'),
                dfa::Input::Character('a'),
                dfa::Input::Character('b'),
            ],
            false
        ),
        Some(2),
    );

    assert_eq!(
        dfa.execute(
            [
                dfa::Input::Character('a'),
                dfa::Input::Character('b'),
                dfa::Input::Character('a'),
                dfa::Input::Character('b'),
            ],
            true
        ),
        Some(4),
    );

    assert_eq!(
        dfa.execute(
            [dfa::Input::Character('c'), dfa::Input::Character('d'),],
            false
        ),
        Some(2),
    );
}

#[test]
fn dfa_execute_not_matching() {
    let dfa = from_regex(
        syntax::Regex::parse_from(&mut Document::from_str("ab(ab)*|cd"))
            .unwrap()
            .unwrap(),
    );

    assert_eq!(dfa.execute([dfa::Input::Character('a'),], false), None,);
    assert_eq!(dfa.execute([dfa::Input::Character('e'),], false), None,);
}
