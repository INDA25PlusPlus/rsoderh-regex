//! Defines Deterministic Finite Automata.

use std::{collections::BTreeSet, io::Write};

#[cfg(test)]
mod tests;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dfa {
    /// A list of, for each state, the transitions which start from it.
    state_transitions: Vec<Vec<Transition>>,
    initial: State,
    accepting: BTreeSet<State>,
}

impl Dfa {
    pub fn new() -> Self {
        Self {
            state_transitions: vec![Vec::new()],
            initial: State(0),
            accepting: BTreeSet::new(),
        }
    }

    pub fn initial(&self) -> State {
        self.initial
    }

    pub fn set_initial(&mut self, initial: State) {
        self.initial = initial;
    }

    pub fn accepting(&self) -> &BTreeSet<State> {
        &self.accepting
    }

    pub fn accepting_mut(&mut self) -> &mut BTreeSet<State> {
        &mut self.accepting
    }

    /// Create new state with no transitions, and return its identifier.
    pub fn add_state(&mut self) -> State {
        let state = State(self.state_transitions.len());
        self.state_transitions.push(Vec::new());
        state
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

    /// Converts `self` to the syntax readable by https://csacademy.com/app/graph_editor/.
    pub fn to_csacademy(&self) -> String {
        let mut out = Vec::new();

        for (state_index, transitions) in self.state_transitions.iter().enumerate() {
            for Transition { input, result } in transitions.iter() {
                write!(&mut out, "{} {} ", state_index, result.0).unwrap();
                match input {
                    Input::Character(chr) => write!(&mut out, "'{}'", chr).unwrap(),
                }
                out.push(b'\n');
            }
        }

        return String::from_utf8(out).unwrap();
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transition {
    input: Input,
    /// The state reached on `input`.
    result: State,
}

/// A transition input, i.e. the character or action which triggers it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Input {
    Character(char),
}

/// Identifies a state in an `Dfa`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct State(
    /// Index into the corresponding `Dfa`'s `state_transitions`.
    usize,
);
