use crate::command::Command;
use crate::rover::Rover;

pub(crate) struct ServoCommand {
    rover: Rover,
}

impl ServoCommand {
    /// Runs the commands up to the first obstacle. The message reports this obstacle.
    pub(crate) fn move_rover(&self, commands: &str) -> (Rover, Option<String>) {
        let mut rover = self.rover.clone();
        for command in commands
            .chars()
            .filter_map(|letter| return Command::try_from(letter).ok())
        {
            match rover.clone().apply(command).check_collision() {
                // The rover stays at its previous position.
                Err((_, message)) => return (rover, Some(message)),
                Ok(moved) => rover = moved,
            }
        }
        return (rover, None);
    }
}

impl From<Rover> for ServoCommand {
    fn from(rover: Rover) -> Self {
        return Self { rover };
    }
}

#[cfg(test)]
mod tests {
    use crate::orientation::Orientation;
    use crate::planet::{Planet, Rock};
    use crate::position::Position;
    use crate::rover::Rover;
    use crate::servo_command::ServoCommand;
    use rstest::rstest;

    #[rstest]
    #[case("", (0, 0), None)]
    #[case("ffrf", (1, 2), None)]
    #[case("f?f", (0, 2), None)]
    #[case("frflf", (0, 1), Some("collision with rock"))]
    fn move_rover(
        #[case] commands: &str,
        #[case] expected: (usize, usize),
        #[case] obstacle: Option<&str>,
    ) {
        let start = Rover::new(
            Position::new(0, 0, Orientation::North),
            Planet::new((10, 10), vec![Rock::new(1, 1)]),
        );

        let (rover, message) = ServoCommand::from(start.unwrap()).move_rover(commands);

        let position = rover.get_position();
        assert_eq!((position.x, position.y), expected);
        assert_eq!(message.as_deref(), obstacle);
    }
}
