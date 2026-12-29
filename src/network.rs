
use std::collections::{HashMap, VecDeque};
use thiserror::Error;
use crate::module::{Module, Pulse, Signal};
use crate::modules::{
    Broadcaster,
    Conjunction,
    FlipFlop,
};

#[derive(Debug, Error)]
pub enum ParseError {
    #[error("Invalid line format: `{content}`")]
    InvalidLine {
        content: String,
    },

    #[error("Empty module name: `{content}`")]
    EmptyModuleName {
        content: String,
    },

    #[error("Unknown module definition: `{content}`")]
    UnknownModuleType {
        content: String,
    },

    #[error("Empty output name: `{content}`")]
    EmptyOutput {
        content: String,
    },

    #[error("Duplicate module definition: `{content}`")]
    DuplicateModule {
        content: String,
    },

    #[error("Missing broadcaster")]
    MissingBroadcaster,
}

pub struct Network {
    modules: HashMap<String, Box<dyn Module>>,
}

impl Network {
    pub fn parse(input: &str) -> Result<Self, ParseError> {
        let mut modules: HashMap<String,Box<dyn Module>> = HashMap::new();
        let mut connections = Vec::new();

        for line in input.lines() {
            let line = line.trim();

            if line.is_empty() {
                continue;
            }

            let (left, right) = line
                .split_once(" -> ")
                .ok_or_else(|| ParseError::InvalidLine {
                    content: line.to_string(),
                })?;

            let left = left.trim();
            let right = right.trim();

            if left.is_empty() {
                return Err(ParseError::EmptyModuleName {
                    content: line.to_string(),
                });
            }

            let outputs: Vec<String> = right
                .split(',')
                .map(|s| s.trim().to_string())
                .collect();

            if outputs.iter().any(|s| s.is_empty()) {
                return Err(ParseError::EmptyOutput {
                    content: line.to_string(),
                });
            }

            let (name, kind) = if left == "broadcaster" {
                ("broadcaster", 'b')
            } else if let Some(name) = left.strip_prefix('%') {
                (name, '%')
            } else if let Some(name) = left.strip_prefix('&') {
                (name, '&')
            } else {
                return Err(ParseError::UnknownModuleType {
                    content: line.to_string(),
                });
            };

            if name.is_empty() {
                return Err(ParseError::EmptyModuleName {
                    content: line.to_string(),
                });
            }

            if modules.contains_key(name) {
                return Err(ParseError::DuplicateModule {
                    content: line.to_string(),
                });
            }

            connections.push((
                name.to_string(),
                outputs.clone(),
            ));

            let module: Box<dyn Module> = match kind {
                'b' => Box::new(Broadcaster {
                    outputs,
                }),
                '%' => Box::new(FlipFlop {
                    is_on: false,
                    outputs,
                }),
                '&' => Box::new(Conjunction {
                    memory: HashMap::new(),
                    outputs,
                }),
                _ => {
                    return Err(ParseError::UnknownModuleType {
                        content: line.to_string(),
                    });
                }
            };

            modules.insert(name.to_string(), module);
        }

        if !modules.contains_key("broadcaster") {
            return Err(ParseError::MissingBroadcaster);
        }

        for (sender, outputs) in connections {
            for receiver in outputs {
                if let Some(module) = modules.get_mut(&receiver) {
                    module.add_input(&sender);
                }
            }
        }

        Ok(Network { modules })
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
            match signal.pulse {
                Pulse::Low => low_count += 1,
                Pulse::High => high_count += 1,
            }

            let outputs = match self.modules.get_mut(&signal.receiver) {
                Some(module) => {
                    module.receive(
                        &signal.sender,
                        signal.pulse,
                    )
                }

                None => vec![],
            };

            for (receiver, pulse) in outputs {
                queue.push_back(Signal {
                    sender: signal.receiver.clone(),
                    receiver,
                    pulse,
                });
            }
        }

        (low_count, high_count)
    }
}
