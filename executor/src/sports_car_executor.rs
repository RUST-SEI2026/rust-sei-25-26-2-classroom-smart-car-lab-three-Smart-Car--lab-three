use crate::Pose;


pub struct SportsCarExecutor {
    pose: Pose,
}

impl SportsCarExecutor {
    pub fn with_pose(pose: Pose) -> Self {
        SportsCarExecutor { pose }
    }

    pub fn execute(&mut self, cmds: &str) {
        for cmd in cmds.chars() {
            match cmd {
                'B' => self.pose.forward(-1),
                'F' => self.pose.forward(1),
                'L' => self.pose.turn_left(),
                'R' => self.pose.turn_right(),
                _ => (),
            }
        }
    }

    pub fn query(&self) -> Pose {
        self.pose
    }
}