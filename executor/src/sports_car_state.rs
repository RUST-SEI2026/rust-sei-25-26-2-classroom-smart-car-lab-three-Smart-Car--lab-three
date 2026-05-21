use crate::action::Action;
use crate::assembler::Assembler;

#[derive(Default, Copy, Clone)]
pub(crate) struct SportsCarState {
    is_reverse: bool,
    is_fast: bool,
}   

impl Assembler for SportsCarState {
    fn move_assemble(&self) -> Vec<Action> {
        let mut actions = Vec::new();
        actions.push(Action::Forward(if self.is_reverse { -1 } else { 1 }));
        actions.push(Action::Forward(if self.is_reverse { -1 } else { 1 }));
        if self.is_fast {
            actions.push(Action::Forward(if self.is_reverse { -1 } else { 1 }));
            actions.push(Action::Forward(if self.is_reverse { -1 } else { 1 }));
        }
        actions
    }

    fn turn_left_assemble(&self) -> Vec<Action> {
        let mut actions = Vec::new();
        //FB状态
        if self.is_fast && self.is_reverse {
            actions.push(Action::Forward(-1));
            actions.push(Action::TurnRight);
            actions.push(Action::Forward(-1));
        } 
        //F状态
        else if self.is_fast {
            actions.push(Action::Forward(1));
            actions.push(Action::TurnLeft);
            actions.push(Action::Forward(1));
        }
        //B状态
        if self.is_reverse{
            actions.push(Action::TurnRight);
            actions.push(Action::Forward(-1));          
        }
        //Normal状态
        else {
            actions.push(Action::TurnLeft);
            actions.push(Action::Forward(1));
        }   

        actions
    }

    fn turn_right_assemble(&self) -> Vec<Action> {
        let mut actions = Vec::new();
        //FB状态
        if self.is_fast && self.is_reverse {
            actions.push(Action::Forward(-1));
            actions.push(Action::TurnLeft);
            actions.push(Action::Forward(-1));
        } 
        //F状态
        else if self.is_fast {
            actions.push(Action::Forward(1));
            actions.push(Action::TurnRight);
            actions.push(Action::Forward(1));
        } 
        //B状态
        if self.is_reverse{
            actions.push(Action::TurnLeft);
            actions.push(Action::Forward(-1));          
        }
        //Normal状态
        else {
            actions.push(Action::TurnRight);
            actions.push(Action::Forward(1));
        }
        
        actions
    }
    fn be_reverse(&mut self) {
        self.is_reverse = !self.is_reverse;
    }
    fn be_fast(&mut self) {
        self.is_fast = !self.is_fast;
    }   
}