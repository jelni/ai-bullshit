use std::collections::{HashMap, VecDeque};

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    #[must_use]
    pub const fn is_opposite(self, other: Self) -> bool {
        matches!(
            (self, other),
            (Self::Up, Self::Down)
                | (Self::Down, Self::Up)
                | (Self::Left, Self::Right)
                | (Self::Right, Self::Left)
        )
    }
}

#[derive(Hash, Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Point {
    pub x: u16,
    pub y: u16,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Snake {
    pub body: VecDeque<Point>,
    #[serde(skip)]
    pub body_map: HashMap<Point, usize>,
    pub direction: Direction,
    #[serde(default)]
    pub direction_queue: std::collections::VecDeque<Direction>,
}

impl Snake {
    #[must_use]
    pub fn new(start: Point) -> Self {
        let mut body = VecDeque::new();
        // Head
        body.push_back(start);
        // Body segments below head (since we face UP)
        body.push_back(Point {
            x: start.x,
            y: start.y + 1,
        });
        body.push_back(Point {
            x: start.x,
            y: start.y + 2,
        });

        let mut body_map = HashMap::with_capacity(3);
        for p in &body {
            *body_map.entry(*p).or_insert(0) += 1;
        }

        Self {
            body,
            body_map,
            direction: Direction::Up,
            direction_queue: std::collections::VecDeque::new(),
        }
    }

    /// # Panics
    ///
    /// Panics if the snake does not have a head (which should never happen unless logic is broken).
    #[must_use]
    pub fn head(&self) -> Point {
        *self.body.front().expect("Snake must have a head")
    }

    pub fn move_to(&mut self, new_head: Point, grow: bool) {
        self.body.push_front(new_head);
        *self.body_map.entry(new_head).or_insert(0) += 1;

        if !grow
            && let Some(tail) = self.body.pop_back()
            && let Some(count) = self.body_map.get_mut(&tail)
        {
            *count -= 1;
            if *count == 0 {
                self.body_map.remove(&tail);
            }
        }
    }

    pub fn rebuild_map(&mut self) {
        self.body_map.clear();
        for p in &self.body {
            *self.body_map.entry(*p).or_insert(0) += 1;
        }
    }

    /// Lose exactly one tail segment (minimum length 3). Returns
    /// whether a segment was actually severed.
    pub fn sever_tail_segment(&mut self) -> bool {
        if self.body.len() <= 3 {
            return false;
        }
        if let Some(tail) = self.body.pop_back()
            && let Some(count) = self.body_map.get_mut(&tail)
        {
            *count -= 1;
            if *count == 0 {
                self.body_map.remove(&tail);
            }
        }
        true
    }

    pub fn shrink_tail(&mut self) {
        // Keep minimum length 3.
        let target_len = std::cmp::max(3, self.body.len() / 2);
        while self.body.len() > target_len {
            if let Some(tail) = self.body.pop_back()
                && let Some(count) = self.body_map.get_mut(&tail)
            {
                *count -= 1;
                if *count == 0 {
                    self.body_map.remove(&tail);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_snake_new() {
        let start = Point {
            x: 5,
            y: 5,
        };
        let snake = Snake::new(start);

        assert_eq!(snake.body.len(), 3);
        assert_eq!(snake.body[0], start);
        assert_eq!(
            snake.body[1],
            Point {
                x: start.x,
                y: start.y + 1
            }
        );
        assert_eq!(
            snake.body[2],
            Point {
                x: start.x,
                y: start.y + 2
            }
        );
        assert_eq!(snake.direction, Direction::Up);
        assert!(snake.direction_queue.is_empty());
    }

    #[test]
    fn test_snake_new_origin() {
        let start = Point {
            x: 0,
            y: 0,
        };
        let snake = Snake::new(start);

        assert_eq!(snake.body.len(), 3);
        assert_eq!(snake.body[0], start);
        assert_eq!(
            snake.body[1],
            Point {
                x: 0,
                y: 1
            }
        );
        assert_eq!(
            snake.body[2],
            Point {
                x: 0,
                y: 2
            }
        );
        assert_eq!(snake.direction, Direction::Up);
        assert!(snake.direction_queue.is_empty());
    }

    #[test]
    fn test_snake_new_large_coordinates() {
        let start = Point {
            x: u16::MAX - 2,
            y: u16::MAX - 2,
        };
        let snake = Snake::new(start);

        assert_eq!(snake.body.len(), 3);
        assert_eq!(snake.body[0], start);
        assert_eq!(
            snake.body[1],
            Point {
                x: u16::MAX - 2,
                y: u16::MAX - 1
            }
        );
        assert_eq!(
            snake.body[2],
            Point {
                x: u16::MAX - 2,
                y: u16::MAX
            }
        );
        assert_eq!(snake.direction, Direction::Up);
        assert!(snake.direction_queue.is_empty());
    }

    #[test]
    fn test_shrink_tail() {
        let start = Point {
            x: 5,
            y: 5,
        };
        let mut snake = Snake::new(start);

        // Grow to length 8
        for i in 0..5 {
            snake.move_to(
                Point {
                    x: 5,
                    y: 4 - i,
                },
                true,
            );
        }
        assert_eq!(snake.body.len(), 8);

        // Shrink should make it length 4
        snake.shrink_tail();
        assert_eq!(snake.body.len(), 4);

        // Ensure body_map matches
        let mut expected_map = HashMap::new();
        for p in &snake.body {
            *expected_map.entry(*p).or_insert(0) += 1;
        }
        assert_eq!(snake.body_map, expected_map);

        // Shrink should not go below length 3
        snake.shrink_tail();
        assert_eq!(snake.body.len(), 3);

        snake.shrink_tail();
        assert_eq!(snake.body.len(), 3);
    }
}
