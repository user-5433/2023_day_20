#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pulse {
    Low,
    High,
}

pub struct Signal {
    pub sender: String,
    pub receiver: String,
    pub pulse: Pulse,
}

pub trait Module {
    fn receive(
        &mut self,
        sender: &str,
        pulse: Pulse,
    ) -> Vec<(String, Pulse)>;

    fn add_input(&mut self, _sender: &str) {}
}