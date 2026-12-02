use super::{Deserialize, Direction, Point, Serialize};
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SawBlade {
    pub position: Point,
    pub dir: Direction,
}
