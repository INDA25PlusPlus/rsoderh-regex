//! Defines Non-deterministic Finite Automata.

use std::collections::{BTreeSet, VecDeque};

use crate::{automata::dfa, syntax};

#[cfg(test)]
mod tests;

pub trait ToNfa {
    fn to_nfa(&self) -> Nfa;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Nfa {
    /// A list of, for each state, the transitions which start from it.
    state_transitions: Vec<Vec<Transition>>,
    initial: State,
    accepting: State,
}

impl Nfa {
    pub fn new() -> Self {
        Self {
            state_transitions: vec![Vec::new()],
            initial: State(0),
            accepting: State(0),
        }
    }

    /// Copy the nodes of `other` into `self` and return the new initial state identifier and
    /// accepting state identifier as a pair.
    fn insert(&mut self, other: &Self) -> (State, State) {
        // The first state index is always 0.
        let first_state_other = 0;
        let first_state_self = self.add_state().0;
        // The difference in IDs between the states in `other` and `self`
        let state_index_offset = first_state_self - first_state_other;

        // Insert remaining states into `self`.
        for _ in other.states().skip(1) {
            self.add_state();
        }

        // Add transitions from `other`, now that all states have IDs in `self`.
        for state_other in other.states() {
            let state_self = State(state_other.0 + state_index_offset);
            self.state_transitions_mut(state_self).extend(
                other
                    .state_transitions(state_other)
                    .iter()
                    .map(|transition_other| Transition {
                        result: State(transition_other.result.0 + state_index_offset),
                        ..*transition_other
                    }),
            );
        }

        (
            State(other.initial.0 + state_index_offset),
            State(other.accepting.0 + state_index_offset),
        )
    }

    /// Create transition from the given state to the other state on `input`.
    pub fn connect_state_to(&mut self, from: State, to: State, input: Input) {
        self.state_transitions_mut(from)
            .push(Transition { input, result: to });
    }

    pub fn state_transitions(&self, state: State) -> &[Transition] {
        &self.state_transitions[state.0]
    }
    pub fn state_transitions_mut(&mut self, state: State) -> &mut Vec<Transition> {
        &mut self.state_transitions[state.0]
    }

    /// Return iterator of all state identifiers in `self`.
    pub fn states(&self) -> impl Iterator<Item = State> {
        (0..self.state_transitions.len()).map(State)
    }

    /// Create new state with no transitions, and return its identifier.
    pub fn add_state(&mut self) -> State {
        let state = State(self.state_transitions.len());
        self.state_transitions.push(Vec::new());
        state
    }

    pub fn initial(&self) -> State {
        self.initial
    }

    #[allow(dead_code)]
    pub fn set_initial(&mut self, initial: State) {
        self.initial = initial;
    }

    pub fn accepting(&self) -> State {
        self.accepting
    }

    #[allow(dead_code)]
    pub fn set_accepting(&mut self, accepting: State) {
        self.accepting = accepting;
    }

    /// Returns the set of states reachable from `state` only via epsilon transitions, including
    /// `state` itself. The states are returned in ascending order.
    pub fn epsilon_reachable_from(&self, state: State) -> BTreeSet<State> {
        let mut visited_states = BTreeSet::<State>::new();
        let mut queue = VecDeque::new();
        queue.push_back(state);

        while let Some(state) = queue.pop_front() {
            visited_states.insert(state);

            for transition in self.state_transitions(state) {
                if transition.input == Input::Epsilon
                    && !visited_states.contains(&transition.result)
                {
                    queue.push_back(transition.result);
                }
            }
        }

        visited_states
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transition {
    pub input: Input,
    /// The state reached on `input`.
    pub result: State,
}

/// Identifies a state in an `Nfa`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct State(
    /// Index into the corresponding `Nfa`'s `state_transitions`.
    usize,
);

/// A transition input, i.e. the character or action which triggers it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Input {
    Epsilon,
    Character(char),
}

impl Input {
    pub fn without_epsilon(&self) -> Option<dfa::Input> {
        match self {
            Input::Epsilon => None,
            Input::Character(chr) => Some(dfa::Input::Character(*chr)),
        }
    }
}

impl ToNfa for syntax::Regex {
    fn to_nfa(&self) -> Nfa {
        self.0.to_nfa()
    }
}

impl ToNfa for syntax::MaybeAlternation {
    fn to_nfa(&self) -> Nfa {
        match self {
            syntax::MaybeAlternation::MaybeConcatenation(node) => node.to_nfa(),
            syntax::MaybeAlternation::Alteranation(node) => node.to_nfa(),
        }
    }
}

impl ToNfa for syntax::Alternation {
    fn to_nfa(&self) -> Nfa {
        // Constructs
        //                 left
        //               O ----> O
        //           e /`         \, e
        // initial -- O            O -- accepting
        //           e \,         /` e
        //              O ----> O
        //                right
        // Note: e = "Epsilon"

        let mut nfa = Nfa::new();
        nfa.accepting = nfa.add_state();

        let left = self.left.to_nfa();
        let (left_initial, left_accepting) = nfa.insert(&left);
        nfa.connect_state_to(nfa.initial, left_initial, Input::Epsilon);
        nfa.connect_state_to(left_accepting, nfa.accepting, Input::Epsilon);

        let right = self.right.to_nfa();
        let (right_initial, right_accepting) = nfa.insert(&right);
        nfa.connect_state_to(nfa.initial, right_initial, Input::Epsilon);
        nfa.connect_state_to(right_accepting, nfa.accepting, Input::Epsilon);

        nfa
    }
}

impl ToNfa for syntax::EmptyConcatenation {
    fn to_nfa(&self) -> Nfa {
        match self {
            syntax::EmptyConcatenation::MaybeConcatenation(node) => node.to_nfa(),
            syntax::EmptyConcatenation::Empty(_) => {
                // Constructs
                // initial -- O -- accepting
                Nfa::new()
            }
        }
    }
}

impl ToNfa for syntax::MaybeConcatenation {
    fn to_nfa(&self) -> Nfa {
        match self {
            syntax::MaybeConcatenation::Atom(node) => node.to_nfa(),
            syntax::MaybeConcatenation::Concatenation(node) => node.to_nfa(),
        }
    }
}

impl ToNfa for syntax::Concatenation {
    fn to_nfa(&self) -> Nfa {
        // Constructs
        //              left   e   right
        // initial -- O --> O --> O --> O -- accepting
        // Note: e = "Epsilon"

        let mut nfa = self.left.to_nfa();

        let right = self.right.to_nfa();
        let (right_initial, right_accepting) = nfa.insert(&right);
        nfa.connect_state_to(nfa.accepting, right_initial, Input::Epsilon);
        nfa.accepting = right_accepting;

        nfa
    }
}

impl ToNfa for syntax::Atom {
    fn to_nfa(&self) -> Nfa {
        match self {
            syntax::Atom::Single(node) => node.to_nfa(),
            syntax::Atom::ZeroOrMore(node) => node.to_nfa(),
            syntax::Atom::OneOrMore(node) => node.to_nfa(),
            syntax::Atom::ZeroOrOne(node) => node.to_nfa(),
        }
    }
}

impl ToNfa for syntax::ZeroOrMore {
    fn to_nfa(&self) -> Nfa {
        // Constructs
        //                  child
        //                O -----> O
        //            e /`    e     \, e
        // initial -- O -----------> O -- accepting
        //            ´\____________/
        //                   e
        // Note: e = "Epsilon"

        let mut nfa = Nfa::new();
        nfa.accepting = nfa.add_state();
        nfa.connect_state_to(nfa.initial, nfa.accepting, Input::Epsilon);
        nfa.connect_state_to(nfa.accepting, nfa.initial, Input::Epsilon);

        let child = self.value.to_nfa();
        let (child_initial, child_accepting) = nfa.insert(&child);
        nfa.connect_state_to(nfa.initial, child_initial, Input::Epsilon);
        nfa.connect_state_to(child_accepting, nfa.accepting, Input::Epsilon);

        nfa
    }
}

impl ToNfa for syntax::OneOrMore {
    fn to_nfa(&self) -> Nfa {
        // Constructs
        //                  child
        //                O -----> O
        //            e /`          \, e
        // initial -- O <----------- O -- accepting
        //                   e
        // Note: e = "Epsilon"

        let mut nfa = Nfa::new();
        nfa.accepting = nfa.add_state();
        nfa.connect_state_to(nfa.accepting, nfa.initial, Input::Epsilon);

        let child = self.value.to_nfa();
        let (child_initial, child_accepting) = nfa.insert(&child);
        nfa.connect_state_to(nfa.initial, child_initial, Input::Epsilon);
        nfa.connect_state_to(child_accepting, nfa.accepting, Input::Epsilon);

        nfa
    }
}

impl ToNfa for syntax::ZeroOrOne {
    fn to_nfa(&self) -> Nfa {
        // Constructs
        //                  child
        //                O -----> O
        //            e /`    e     \, e
        // initial -- O -----------> O -- accepting
        // Note: e = "Epsilon"

        let mut nfa = Nfa::new();
        nfa.accepting = nfa.add_state();
        nfa.connect_state_to(nfa.initial, nfa.accepting, Input::Epsilon);

        let child = self.value.to_nfa();
        let (child_initial, child_accepting) = nfa.insert(&child);
        nfa.connect_state_to(nfa.initial, child_initial, Input::Epsilon);
        nfa.connect_state_to(child_accepting, nfa.accepting, Input::Epsilon);

        nfa
    }
}

impl ToNfa for syntax::CharacterOrGrouped {
    fn to_nfa(&self) -> Nfa {
        match self {
            syntax::CharacterOrGrouped::Character(node) => node.to_nfa(),
            syntax::CharacterOrGrouped::Grouped(node, _) => node.to_nfa(),
        }
    }
}

impl ToNfa for syntax::Character {
    fn to_nfa(&self) -> Nfa {
        let mut nfa = Nfa::new();
        nfa.accepting = nfa.add_state();
        nfa.connect_state_to(nfa.initial, nfa.accepting, Input::Character(self.character));

        nfa
    }
}
