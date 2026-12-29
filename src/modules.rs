
use std::collections::HashMap;
use thiserror::Error;
use crate::module::{Gate, Module, ModuleKind, Pulse};

#[derive(Debug, Error)]
pub enum ModulesError {
    #[error("Missing broadcaster")]
    MissingBroadcaster,

    #[error("Duplicate module: `{0}`")]
    DuplicateModule(String),
}

struct Broadcaster {
    outputs: Vec<String>,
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

struct FlipFlop {
    is_on: bool,
    outputs: Vec<String>,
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

        let output = match self.is_on {
            true => Pulse::High,
            false => Pulse::Low,
        };

        self.outputs
            .iter()
            .map(|name| (name.clone(), output))
            .collect()
    }
}

struct Conjunction {
    memory: HashMap<String, Pulse>,
    outputs: Vec<String>,
}

impl Module for Conjunction {
    fn receive(
        &mut self,
        sender: &str,
        pulse: Pulse,
    ) -> Vec<(String, Pulse)> {
        self.memory.insert(sender.to_string(), pulse);

        let output = match self.memory
            .values()
            .all(|&pulse| pulse == Pulse::High)
        {
            true => Pulse::Low,
            false => Pulse::High,
        };

        self.outputs
            .iter()
            .map(|name| (name.clone(), output))
            .collect()
    }

    fn add_input(&mut self, sender: &str) {
        self.memory.insert(sender.to_string(), Pulse::Low);
    }
}

pub struct Modules {
    modules: HashMap<String, Box<dyn Module>>,
}

impl Modules {
    pub fn new(gates: Vec<Gate>) -> Result<Self, ModulesError> {
        let connections: Vec<(String, String)> = gates
            .iter()
            .flat_map(|gate| {
                gate.outputs.iter().map(move |output| {
                    (gate.name.clone(), output.clone())
                })
            })
            .collect();

        let mut modules: HashMap<String, Box<dyn Module>> = HashMap::new();
        let mut contains_broadcaster = false;

        for gate in gates.into_iter() {
            let Gate {name,kind,outputs,} = gate;

            if modules.contains_key(&name) {
                return Err(ModulesError::DuplicateModule(name));
            }

            if name == "broadcaster" && kind == ModuleKind::Broadcaster
            {
                contains_broadcaster = true;
            }

            let module: Box<dyn Module> = match kind {
                ModuleKind::Broadcaster => {
                    Box::new(Broadcaster { outputs })
                }
                ModuleKind::FlipFlop => {
                    Box::new(FlipFlop {
                        is_on: false,
                        outputs,
                    })
                }
                ModuleKind::Conjunction => {
                    Box::new(Conjunction {
                        memory: HashMap::new(),
                        outputs,
                    })
                }
            };

            modules.insert(name, module);
        }

        if !contains_broadcaster {
            return Err(ModulesError::MissingBroadcaster);
        }

        for (sender, receiver) in connections.into_iter() {
            if let Some(module) = modules.get_mut(&receiver) {
                module.add_input(&sender);
            }
        }

        Ok(Self { modules })
    }

    pub fn receive(
        &mut self,
        receiver: &str,
        sender: &str,
        pulse: Pulse,
    ) -> Vec<(String, Pulse)> {
        match self.modules.get_mut(receiver) {
            Some(module) => module.receive(sender, pulse),
            None => vec![],
        }
    }
}
