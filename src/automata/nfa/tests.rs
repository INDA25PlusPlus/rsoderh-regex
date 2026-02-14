use std::collections::BTreeSet;

use crate::{
    automata::nfa::{Input, Nfa, State, ToNfa, Transition},
    parse::{Document, Parser},
    syntax,
};

#[test]
fn nfa_insert() {
    let mut parent = Nfa::new();
    let mut child = Nfa::new();
    child.accepting = child.add_state();
    child.connect_state_to(child.initial, child.accepting, Input::Epsilon);
    child.connect_state_to(child.accepting, child.initial, Input::Epsilon);

    similar_asserts::assert_eq!(parent.insert(&child), (State(1), State(2)));

    similar_asserts::assert_eq!(
        parent,
        Nfa {
            state_transitions: vec![
                // 0
                vec![],
                // 1
                vec![Transition {
                    input: Input::Epsilon,
                    result: State(2),
                },],
                // 2
                vec![Transition {
                    input: Input::Epsilon,
                    result: State(1),
                },],
            ],
            initial: State(0),
            accepting: State(0),
        },
    )
}

#[test]
fn nfa_epsilon_reachable() {
    // Constructs
    // (1 conects to itself on '1')
    //                  '1'
    //                   ↷
    //           '0' ,-> 1 -. '1'
    //             /    /\   \,
    // initial -- 0   e |     3
    //            \     | '0'/`
    //           e `--> 2 <-´ '0'
    let mut nfa = Nfa::new();
    let state_0 = nfa.initial();
    let state_1 = nfa.add_state();
    let state_2 = nfa.add_state();
    let state_3 = nfa.add_state();

    nfa.connect_state_to(state_0, state_1, Input::Character('0'));
    nfa.connect_state_to(state_1, state_1, Input::Character('1'));
    nfa.connect_state_to(state_1, state_3, Input::Character('1'));
    nfa.connect_state_to(state_0, state_2, Input::Epsilon);
    nfa.connect_state_to(state_2, state_1, Input::Epsilon);
    nfa.connect_state_to(state_2, state_3, Input::Character('0'));
    nfa.connect_state_to(state_3, state_2, Input::Character('0'));

    assert_eq!(
        nfa.epsilon_reachable_from(state_0),
        BTreeSet::from([State(0), State(1), State(2)])
    );
    assert_eq!(
        nfa.epsilon_reachable_from(state_1),
        BTreeSet::from([State(1)])
    );
    assert_eq!(
        nfa.epsilon_reachable_from(state_2),
        BTreeSet::from([State(1), State(2)])
    );
    assert_eq!(
        nfa.epsilon_reachable_from(state_3),
        BTreeSet::from([State(3)])
    );
}

#[test]
fn nfa_example() {
    let regex = syntax::Regex::parse_from(&mut Document::from_str("(ab)*|cd"))
        .unwrap()
        .unwrap();

    regex.to_nfa();

    similar_asserts::assert_eq!(
        regex.to_nfa(),
        Nfa {
            state_transitions: vec![
                // 0
                vec![
                    Transition {
                        input: Input::Epsilon,
                        result: State(2),
                    },
                    Transition {
                        input: Input::Epsilon,
                        result: State(8),
                    },
                ],
                // 1
                vec![],
                // 2
                vec![
                    Transition {
                        input: Input::Epsilon,
                        result: State(3),
                    },
                    Transition {
                        input: Input::Epsilon,
                        result: State(4),
                    },
                ],
                // 3
                vec![
                    Transition {
                        input: Input::Epsilon,
                        result: State(2),
                    },
                    Transition {
                        input: Input::Epsilon,
                        result: State(1),
                    },
                ],
                // 4
                vec![Transition {
                    input: Input::Character('a'),
                    result: State(5),
                },],
                // 5
                vec![Transition {
                    input: Input::Epsilon,
                    result: State(6),
                },],
                // 6
                vec![Transition {
                    input: Input::Character('b'),
                    result: State(7),
                },],
                // 7
                vec![Transition {
                    input: Input::Epsilon,
                    result: State(3),
                },],
                // 8
                vec![Transition {
                    input: Input::Character('c'),
                    result: State(9),
                },],
                // 9
                vec![Transition {
                    input: Input::Epsilon,
                    result: State(10),
                },],
                // 10
                vec![Transition {
                    input: Input::Character('d'),
                    result: State(11),
                },],
                // 11
                vec![Transition {
                    input: Input::Epsilon,
                    result: State(1),
                },],
            ],
            initial: State(0),
            accepting: State(1),
        }
    )
}
