
use std::collections::VecDeque;
use thiserror::Error;
use crate::module::{Gate, ModuleKind, Pulse};
use crate::modules::{Modules, ModulesError};

#[derive(Debug, Error)]
pub enum ParseError {
    #[error("Invalid line format: `{0}`")]
    InvalidLine(String),

    #[error("Empty module name: `{0}`")]
    EmptyModuleName(String),

    #[error("Unknown module definition: `{0}`")]
    UnknownModuleType(String),

    #[error("Empty output name: `{0}`")]
    EmptyOutput(String),
}

#[derive(Debug, Error)]
pub enum NetworkError {
    #[error(transparent)]
    Parse(#[from] ParseError),

    #[error(transparent)]
    Modules(#[from] ModulesError),
}

struct Signal {
    sender: String,
    receiver: String,
    pulse: Pulse,
}

pub struct Network {
    modules: Modules,
}

impl Network {
    pub fn parse(input: &str) -> Result<Self, NetworkError> {
        let mut gates = Vec::new();

        for line in input.lines() {
            let line = line.trim();

            if line.is_empty() {
                continue;
            }

            let (left, right) = line
                .split_once("->")
                .ok_or_else(|| {
                    ParseError::InvalidLine(line.to_string())
                })?;

            let left = left.trim();
            let right = right.trim();

            if left.is_empty() {
                return Err(
                    ParseError::EmptyModuleName(line.to_string()).into()
                );
            }

            let (name, kind) = ModuleKind::from_definition(left)
                .ok_or_else(|| {
                    ParseError::UnknownModuleType(line.to_string())
                })?;

            if name.is_empty() {
                return Err(
                    ParseError::EmptyModuleName(line.to_string()).into()
                );
            }

            let outputs: Vec<String> = right
                .split(',')
                .map(|output| output.trim().to_string())
                .collect();

            if outputs.iter().any(|output| output.is_empty()) {
                return Err(
                    ParseError::EmptyOutput(line.to_string()).into()
                );
            }

            gates.push(Gate {
                name: name.to_string(),
                kind,
                outputs,
            });
        }

        let modules = Modules::new(gates)?;

        Ok(Self { modules })
    }

    pub fn press_button(&mut self) -> (usize, usize) {
        let mut queue = VecDeque::new();

        queue.push_back(Signal {
            sender: "button".to_string(),
            receiver: "broadcaster".to_string(),
            pulse: Pulse::Low,
        });

        let mut low_count = 0;
        let mut high_count = 0;

        while let Some(signal) = queue.pop_front() {
            let Signal {
                sender,
                receiver,
                pulse,
            } = signal;

            match pulse {
                Pulse::Low => low_count += 1,
                Pulse::High => high_count += 1,
            }

            let outputs = self.modules.receive(
                &receiver,
                &sender,
                pulse,
            );

            for (next_receiver, next_pulse) in outputs.into_iter() {
                queue.push_back(Signal {
                    sender: receiver.clone(),
                    receiver: next_receiver,
                    pulse: next_pulse,
                });
            }
        }

        (low_count, high_count)
    }
}
