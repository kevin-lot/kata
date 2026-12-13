use crate::orientation::Orientation;

#[derive(Debug, Copy, Clone)]
pub(crate) struct Position {
    pub x: usize,
    pub y: usize,
    pub orientation: Orientation,
}
impl Position {
    pub(crate) const fn new(x: usize, y: usize, orientation: Orientation) -> Self {
        return Self { x, y, orientation };
    }

    pub(crate) const fn move_backward(self, limit_x: usize, limit_y: usize) -> Self {
        let (x, y) = match self.orientation {
            Orientation::East => (Self::decrement(self.x, limit_x), self.y),
            Orientation::North => (self.x, Self::decrement(self.y, limit_y)),
            Orientation::South => (self.x, Self::increment(self.y, limit_y)),
            Orientation::West => (Self::increment(self.x, limit_x), self.y),
        };

        return Self {
            x,
            y,
            orientation: self.orientation,
        };
    }

    pub(crate) const fn move_forward(self, limit_x: usize, limit_y: usize) -> Self {
        let (x, y) = match self.orientation {
            Orientation::East => (Self::increment(self.x, limit_x), self.y),
            Orientation::North => (self.x, Self::increment(self.y, limit_y)),
            Orientation::South => (self.x, Self::decrement(self.y, limit_y)),
            Orientation::West => (Self::decrement(self.x, limit_x), self.y),
        };

        return Self {
            x,
            y,
            orientation: self.orientation,
        };
    }

    pub(crate) const fn pivot_left(self) -> Self {
        return Self {
            orientation: self.orientation.pivot_left(),
            ..self
        };
    }

    pub(crate) const fn pivot_right(self) -> Self {
        return Self {
            orientation: self.orientation.pivot_right(),
            ..self
        };
    }

    const fn decrement(value: usize, limit: usize) -> usize {
        match value.checked_sub(1) {
            None => return limit,
            Some(previous) => return previous,
        }
    }

    const fn increment(value: usize, limit: usize) -> usize {
        if value >= limit {
            return 0;
        }
        return value.saturating_add(1);
    }
}

#[cfg(test)]
mod tests {
    use crate::orientation::Orientation;
    use crate::position::Position;
    use rstest::rstest;

    #[rstest]
    #[case(Orientation::North, (5, 4, Orientation::North))]
    #[case(Orientation::West, (6, 5, Orientation::West))]
    #[case(Orientation::South, (5, 6, Orientation::South))]
    #[case(Orientation::East, (4, 5, Orientation::East))]
    fn move_backward(#[case] input: Orientation, #[case] expected: (usize, usize, Orientation)) {
        let position = Position::new(5, 5, input);

        let new_position = position.move_backward(100, 100);
        assert_eq!(new_position.x, expected.0);
        assert_eq!(new_position.y, expected.1);
        assert_eq!(new_position.orientation, expected.2);
    }

    #[rstest]
    #[case(Orientation::North, (5, 6, Orientation::North))]
    #[case(Orientation::West, (4, 5, Orientation::West))]
    #[case(Orientation::South, (5, 4, Orientation::South))]
    #[case(Orientation::East, (6, 5, Orientation::East))]
    fn move_forward(#[case] input: Orientation, #[case] expected: (usize, usize, Orientation)) {
        let position = Position::new(5, 5, input);

        let new_position = position.move_forward(100, 100);
        assert_eq!(new_position.x, expected.0);
        assert_eq!(new_position.y, expected.1);
        assert_eq!(new_position.orientation, expected.2);
    }

    #[rstest]
    #[case(Orientation::East, (9, 0), (0, 0))]
    #[case(Orientation::North, (0, 4), (0, 0))]
    #[case(Orientation::South, (0, 0), (0, 4))]
    #[case(Orientation::West, (0, 0), (9, 0))]
    fn moves_wrap_at_the_edges(
        #[case] orientation: Orientation,
        #[case] edge: (usize, usize),
        #[case] opposite: (usize, usize),
    ) {
        let forward = Position::new(edge.0, edge.1, orientation).move_forward(9, 4);
        assert_eq!((forward.x, forward.y), opposite);

        let backward = Position::new(opposite.0, opposite.1, orientation).move_backward(9, 4);
        assert_eq!((backward.x, backward.y), edge);
    }

    #[rstest]
    #[case(Orientation::North, Orientation::West)]
    #[case(Orientation::West, Orientation::South)]
    #[case(Orientation::South, Orientation::East)]
    #[case(Orientation::East, Orientation::North)]
    fn pivot_left(#[case] input: Orientation, #[case] expected: Orientation) {
        let position = Position::new(5, 5, input);

        let new_position = position.pivot_left();
        assert_eq!(new_position.x, 5);
        assert_eq!(new_position.y, 5);
        assert_eq!(new_position.orientation, expected);
    }

    #[rstest]
    #[case(Orientation::North, Orientation::East)]
    #[case(Orientation::West, Orientation::North)]
    #[case(Orientation::South, Orientation::West)]
    #[case(Orientation::East, Orientation::South)]
    fn pivot_right(#[case] input: Orientation, #[case] expected: Orientation) {
        let position = Position::new(5, 5, input);

        let new_position = position.pivot_right();
        assert_eq!(new_position.x, 5);
        assert_eq!(new_position.y, 5);
        assert_eq!(new_position.orientation, expected);
    }
}
