use crate::command::Command;
use crate::rover::Rover;

pub(crate) struct ServoCommand {
    rover: Rover,
}

impl From<Rover> for ServoCommand {
    fn from(rover: Rover) -> Self {
        return Self { rover };
    }
}

impl ServoCommand {
    pub(crate) fn move_rover(&self, commands: &str) -> (Rover, Vec<String>) {
        return commands.chars().fold(
            (self.rover.clone(), Vec::new()),
            |(rover, mut collisions), char| {
                let command = match Command::try_from(char) {
                    Ok(cmd) => cmd,
                    Err(()) => return (rover, collisions),
                };

                match rover.clone().apply(command).check_collision() {
                    Ok(new_rover) => return (new_rover, collisions),
                    Err((_, message)) => {
                        collisions.push(message);
                        return (rover, collisions); // rover stays at previous position
                    }
                }
            },
        );
    }
}
