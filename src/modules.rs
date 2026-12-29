
use std::collections::HashMap;
use crate::module::{Module, Pulse};

pub struct Broadcaster {
    pub outputs: Vec<String>,
}

impl Module for Broadcaster {
    fn receive(
        &mut self,
        _sender: &str,
        pulse: Pulse,
    ) -> Vec<(String, Pulse)> {
        self.outputs
            .iter()
            .map(|output| (output.clone(), pulse))
            .collect()
    }
}

pub struct FlipFlop {
    pub is_on: bool,
    pub outputs: Vec<String>,
}

impl Module for FlipFlop {
    fn receive(
        &mut self,
        _sender: &str,
        pulse: Pulse,
    ) -> Vec<(String, Pulse)> {

        if pulse == Pulse::High {
            return vec![];
        }

        self.is_on = !self.is_on;

        let output = if self.is_on {
            Pulse::High
        } else {
            Pulse::Low
        };

        self.outputs
            .iter()
            .map(|name| (name.clone(), output))
            .collect()
    }
}

pub struct Conjunction {
    pub memory: HashMap<String, Pulse>,
    pub outputs: Vec<String>,
}

impl Module for Conjunction {
    fn receive(
        &mut self,
        sender: &str,
        pulse: Pulse,
    ) -> Vec<(String, Pulse)> {

        self.memory.insert(sender.to_string(), pulse);

        let all_high = self.memory
            .values()
            .all(|&p| p == Pulse::High);

        let output = if all_high {
            Pulse::Low
        } else {
            Pulse::High
        };

        self.outputs
            .iter()
            .map(|name| (name.clone(), output))
            .collect()
    }

    fn add_input(&mut self, sender: &str) {
        self.memory.insert(
            sender.to_string(),
            Pulse::Low,
        );
    }
}
