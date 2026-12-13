use crate::orientation::Orientation::East;
use crate::orientation::Orientation::North;
use crate::orientation::Orientation::South;
use crate::orientation::Orientation::West;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum Orientation {
    East,
    North,
    South,
    West,
}
impl Orientation {
    pub(crate) const fn pivot_left(self) -> Self {
        match self {
            North => return West,
            East => return North,
            South => return East,
            West => return South,
        }
    }

    pub(crate) const fn pivot_right(self) -> Self {
        match self {
            North => return East,
            West => return North,
            South => return West,
            East => return South,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Orientation::{East, North, South, West};

    #[test]
    fn pivot_left() {
        assert_eq!(North.pivot_left(), West);
        assert_eq!(West.pivot_left(), South);
        assert_eq!(South.pivot_left(), East);
        assert_eq!(East.pivot_left(), North);
    }

    #[test]
    fn pivot_right() {
        assert_eq!(North.pivot_right(), East);
        assert_eq!(East.pivot_right(), South);
        assert_eq!(South.pivot_right(), West);
        assert_eq!(West.pivot_right(), North);
    }
}
