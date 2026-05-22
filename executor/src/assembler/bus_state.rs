use crate::Action;
use crate::Assembler;

#[derive(Default, Copy, Clone)]
pub struct BusState {
    is_reverse: bool,
    is_fast: bool,
}

impl Assembler for BusState {
    fn move_assemble(&self) -> Vec<Action> {
        todo!()
    }

    fn turn_left_assemble(&self) -> Vec<Action> {
        todo!()
    }

    fn turn_right_assemble(&self) -> Vec<Action> {
        todo!()
    }

    fn be_reverse(&mut self) {
        self.is_reverse = !self.is_reverse;
    }

    fn be_fast(&mut self) {
        self.is_fast = !self.is_fast;
    }
}