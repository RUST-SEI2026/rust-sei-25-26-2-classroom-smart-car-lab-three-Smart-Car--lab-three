use crate::{Executor, Pose};
use crate::assembler::bus_state::BusState;

pub struct BusExecutor;

impl BusExecutor {
    pub fn with_pose(pose: Pose) -> Executor {
        Executor{
            pose,
            state: Box::new(BusState::default()),
        }
    }
}