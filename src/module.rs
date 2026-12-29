
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pulse {
    Low,
    High,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModuleKind {
    Broadcaster,
    FlipFlop,
    Conjunction,
}

impl ModuleKind {
    pub fn from_definition(definition: &str) -> Option<(&str, Self)> {
        if definition == "broadcaster" {
            Some(("broadcaster", Self::Broadcaster))
        } else if let Some(name) = definition.strip_prefix('%') {
            Some((name, Self::FlipFlop))
        } else if let Some(name) = definition.strip_prefix('&') {
            Some((name, Self::Conjunction))
        } else {
            None
        }
    }
}

pub struct Gate {
    pub name: String,
    pub kind: ModuleKind,
    pub outputs: Vec<String>,
}

pub trait Module {
    fn receive(
        &mut self,
        sender: &str,
        pulse: Pulse,
    ) -> Vec<(String, Pulse)>;

    fn add_input(&mut self, _sender: &str) {}
}
