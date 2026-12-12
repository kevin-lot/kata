mod command;
mod orientation;
mod planet;
mod position;
mod rover;
mod servo_command;

use std::io::{self, ErrorKind, Write};

use crate::orientation::Orientation;
use crate::planet::{Planet, Rock};
use crate::position::Position;
use crate::rover::Rover;
use crate::servo_command::ServoCommand;

fn explore<W>(output: &mut W) -> io::Result<()>
where
    W: Write,
{
    // init
    let start = match Rover::new(
        Position::new(0, 0, Orientation::North),
        Planet::new((10, 10), vec![Rock::new(1, 1)]),
    ) {
        Err(error) => return writeln!(output, "Failed to create rover: {error}"),
        Ok(rover) => rover,
    };
    let servo_command = ServoCommand::from(start);

    // command
    let commands = "frfffffff";
    let (rover, obstacle) = servo_command.move_rover(commands);
    match obstacle {
        None => {}
        Some(message) => match writeln!(output, "{message}") {
            Err(error) => return Err(error),
            Ok(()) => {}
        },
    }

    return print_map(output, &rover);
}

fn main() -> io::Result<()> {
    match explore(&mut io::stdout().lock()) {
        // The reader closed the pipe: it needs no more lines.
        Err(error) if error.kind() == ErrorKind::BrokenPipe => return Ok(()),
        result => return result,
    }
}

/// Prints the planet map: "R" is the rover, "X" is a rock and "." is an empty space.
fn print_map<W>(output: &mut W, rover: &Rover) -> io::Result<()>
where
    W: Write,
{
    let planet = rover.get_planet();
    let (size_x, size_y) = planet.get_size();
    let position = rover.get_position();

    match writeln!(output, "Planet map:") {
        Err(error) => return Err(error),
        Ok(()) => {}
    }
    for y in (0..size_y).rev() {
        let line: String = (0..size_x)
            .map(|x| {
                if x == position.x && y == position.y {
                    return 'R';
                }
                if planet.get_rocks().contains(&Rock::new(x, y)) {
                    return 'X';
                }
                return '.';
            })
            .collect();
        match writeln!(output, "{line}") {
            Err(error) => return Err(error),
            Ok(()) => {}
        }
    }
    return Ok(());
}
