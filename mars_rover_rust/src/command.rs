#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Command {
    MoveBackward,
    MoveForward,
    PivotLeft,
    PivotRight,
}

impl TryFrom<char> for Command {
    type Error = ();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'b' => return Ok(Self::MoveBackward),
            'f' => return Ok(Self::MoveForward),
            'l' => return Ok(Self::PivotLeft),
            'r' => return Ok(Self::PivotRight),
            _ => return Err(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::command::Command;
    use rstest::rstest;

    #[rstest]
    #[case('b', Command::MoveBackward)]
    #[case('f', Command::MoveForward)]
    #[case('l', Command::PivotLeft)]
    #[case('r', Command::PivotRight)]
    fn try_from(#[case] input: char, #[case] expected: Command) {
        let command = Command::try_from(input);
        assert!(command.is_ok());
        assert_eq!(command.unwrap(), expected);

        Command::try_from('a').unwrap_err();
    }
}
