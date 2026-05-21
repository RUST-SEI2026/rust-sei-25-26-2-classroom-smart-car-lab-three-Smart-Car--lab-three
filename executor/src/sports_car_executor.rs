use crate::{Executor, Pose};
use crate::sports_car_state::SportsCarState;

pub struct SportsCarExecutor;

impl SportsCarExecutor {
    pub fn with_pose(pose: Pose) -> Executor {
        Executor{
            pose,
            state: Box::new(SportsCarState::default()),
        }
    }
}