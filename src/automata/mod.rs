//! Contains stuff for deterministic and non-deterministic finite automata.

use std::{
    collections::{BTreeMap, BTreeSet, HashMap, VecDeque},
    sync::Arc,
};

use crate::{automata::nfa::ToNfa, syntax};

pub mod dfa;
pub mod nfa;

pub fn from_regex(regex: syntax::Regex) -> dfa::Dfa {
    powerset_construction(&regex.to_nfa())
}

/// Construct DFA from NFA via powerset construction.
fn powerset_construction(nfa: &nfa::Nfa) -> dfa::Dfa {
    let mut dfa = dfa::Dfa::new();

    // TODO: This has a time complexity of O(n^2).
    // Dictionary which maps states from `nfa` to the set of states in `nfa` reachable from it via
    // epsilon transitions, including itself.
    let reachable_states = nfa
        .states()
        .map(|state| (state, Arc::new(nfa.epsilon_reachable_from(state))))
        .collect::<HashMap<nfa::State, Arc<BTreeSet<nfa::State>>>>();

    // Dictionary which maps set of `nfa` relative states to their corresponding state in `dfa`.
    let mut state_mappings = HashMap::<Arc<BTreeSet<nfa::State>>, dfa::State>::new();

    // Queue of nfa state sets to be processed
    let mut pending_states = VecDeque::<Arc<BTreeSet<nfa::State>>>::new();
    pending_states.push_back(reachable_states[&nfa.initial()].clone());
    state_mappings.insert(reachable_states[&nfa.initial()].clone(), dfa.initial());

    while let Some(states_nfa) = pending_states.pop_front() {
        let state_dfa = state_mappings[&states_nfa];
        if states_nfa.contains(&nfa.accepting()) {
            dfa.accepting_mut().insert(state_dfa);
        }

        // Dictionary which maps the encountered inputs to the set of all states in `nfa`
        // reachable via their transitions, either directly or indirectly via epsilon
        // transitions.
        let mut inputs = BTreeMap::<dfa::Input, BTreeSet<nfa::State>>::new();

        for state_nfa in states_nfa.iter() {
            for transition in nfa.state_transitions(*state_nfa) {
                if let Some(input) = transition.input.without_epsilon() {
                    let result_states_nfa = inputs.entry(input).or_insert(BTreeSet::new());
                    result_states_nfa.extend(reachable_states[&transition.result].iter());
                }
            }
        }

        for (input, results_nfa) in inputs.into_iter() {
            let result_state_dfa = match state_mappings.get(&results_nfa) {
                Some(state) => *state,
                None => {
                    // Result states set hasn't been visited before, create state in `dfa` and
                    // push to queue.
                    let result_state = dfa.add_state();
                    let results_nfa = Arc::new(results_nfa);
                    state_mappings.insert(results_nfa.clone(), result_state);
                    pending_states.push_back(results_nfa);
                    result_state
                }
            };

            dfa.connect_state_to(state_dfa, result_state_dfa, input);
        }
    }

    dfa
}
