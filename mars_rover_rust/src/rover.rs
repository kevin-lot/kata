use crate::command::Command;
use crate::planet::Planet;
use crate::planet::Rock;
use crate::position::Position;

pub(crate) type CollisionError = (Rover, String);

#[derive(Debug, Clone)]
pub(crate) struct Rover {
    position: Position,
    planet: Planet,
}
impl Rover {
    pub(crate) fn new(position: Position, planet: Planet) -> Result<Self, String> {
        let rover = Self { position, planet };

        if !rover.valid_position() {
            return Err(String::from("out of bounds"));
        }

        match rover.check_collision() {
            Err(_) => return Err(String::from("rover crashes directly on a rock")),
            Ok(valid) => return Ok(valid),
        }
    }

    pub(crate) fn apply(self, command: Command) -> Self {
        let limit_x = self.planet.get_size().0.saturating_sub(1);
        let limit_y = self.planet.get_size().1.saturating_sub(1);
        match command {
            Command::MoveBackward => {
                return Self {
                    position: self.position.move_backward(limit_x, limit_y),
                    planet: self.planet,
                };
            }
            Command::MoveForward => {
                return Self {
                    position: self.position.move_forward(limit_x, limit_y),
                    planet: self.planet,
                };
            }
            Command::PivotLeft => {
                return Self {
                    position: self.position.pivot_left(),
                    planet: self.planet,
                };
            }
            Command::PivotRight => {
                return Self {
                    position: self.position.pivot_right(),
                    planet: self.planet,
                };
            }
        }
    }

    pub(crate) fn check_collision(self) -> Result<Self, CollisionError> {
        let virtual_rock = Rock::new(self.position.x, self.position.y);
        if self.planet.get_rocks().contains(&virtual_rock) {
            return Err((self, String::from("collision with rock")));
        }
        return Ok(self);
    }

    pub(crate) fn get_planet(&self) -> Planet {
        return self.planet.clone();
    }

    pub(crate) const fn get_position(&self) -> Position {
        return self.position;
    }

    const fn valid_position(&self) -> bool {
        return self.position.x < self.planet.get_size().0
            && self.position.y < self.planet.get_size().1;
    }
}

#[cfg(test)]
mod tests {
    use crate::orientation::Orientation;
    use crate::planet::Rock;
    use crate::rover::{Command, Planet, Position, Rover};
    use rstest::rstest;

    #[test]
    fn new() {
        let beyond_x = Rover::new(
            Position::new(20, 0, Orientation::North),
            Planet::new((10, 10), vec![]),
        );
        beyond_x.unwrap_err();

        let beyond_y = Rover::new(
            Position::new(0, 20, Orientation::North),
            Planet::new((10, 10), vec![]),
        );
        beyond_y.unwrap_err();

        let on_rock = Rover::new(
            Position::new(5, 5, Orientation::North),
            Planet::new((10, 10), vec![Rock::new(5, 5)]),
        );
        on_rock.unwrap_err();

        let valid = Rover::new(
            Position::new(5, 5, Orientation::North),
            Planet::new((10, 10), vec![]),
        );
        valid.unwrap();
    }

    #[rstest]
    #[case((Orientation::North, Command::MoveBackward), (5, 4, Orientation::North))]
    #[case((Orientation::North, Command::MoveForward), (5, 6, Orientation::North))]
    #[case((Orientation::North, Command::PivotLeft), (5, 5, Orientation::West))]
    #[case((Orientation::North, Command::PivotRight), (5, 5, Orientation::East))]
    #[case((Orientation::West, Command::MoveBackward), (6, 5, Orientation::West))]
    #[case((Orientation::West, Command::MoveForward), (4, 5, Orientation::West))]
    #[case((Orientation::West, Command::PivotLeft), (5, 5, Orientation::South))]
    #[case((Orientation::West, Command::PivotRight), (5, 5, Orientation::North))]
    #[case((Orientation::South, Command::MoveBackward), (5, 6, Orientation::South))]
    #[case((Orientation::South, Command::MoveForward), (5, 4, Orientation::South))]
    #[case((Orientation::South, Command::PivotLeft), (5, 5, Orientation::East))]
    #[case((Orientation::South, Command::PivotRight), (5, 5, Orientation::West))]
    #[case((Orientation::East, Command::MoveBackward), (4, 5, Orientation::East))]
    #[case((Orientation::East, Command::MoveForward), (6, 5, Orientation::East))]
    #[case((Orientation::East, Command::PivotLeft), (5, 5, Orientation::North))]
    #[case((Orientation::East, Command::PivotRight), (5, 5, Orientation::South))]
    fn apply(#[case] input: (Orientation, Command), #[case] expected: (usize, usize, Orientation)) {
        let rover =
            Rover::new(Position::new(5, 5, input.0), Planet::new((10, 10), vec![])).unwrap();

        let new_rover = rover.apply(input.1);

        assert_eq!(new_rover.position.x, expected.0);
        assert_eq!(new_rover.position.y, expected.1);
        assert_eq!(new_rover.position.orientation, expected.2);
    }

    #[test]
    fn check_collision() {
        use crate::orientation::Orientation;
        use crate::planet::Planet;
        use crate::planet::Rock;
        use crate::position::Position;
        use crate::rover::Rover;

        let rover = Rover::new(
            Position::new(2, 2, Orientation::North),
            Planet::new((5, 5), vec![Rock::new(4, 4), Rock::new(1, 3)]),
        );
        assert!(rover.is_ok());
        rover.unwrap().check_collision().unwrap();

        let on_rock = Rover::new(
            Position::new(1, 3, Orientation::South),
            Planet::new((5, 5), vec![Rock::new(1, 3), Rock::new(4, 4)]),
        );
        on_rock.unwrap_err();
    }
}
