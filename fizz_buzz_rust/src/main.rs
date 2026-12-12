use std::io::{self, ErrorKind, Write};

const fn is_buzz(number: i32) -> bool {
    return number % 5 == 0;
}

const fn is_fizz(number: i32) -> bool {
    return number % 3 == 0;
}

fn main() -> io::Result<()> {
    match print_numbers(&mut io::stdout().lock()) {
        // The reader closed the pipe: it needs no more lines.
        Err(error) if error.kind() == ErrorKind::BrokenPipe => return Ok(()),
        result => return result,
    }
}

fn print_numbers<W>(output: &mut W) -> io::Result<()>
where
    W: Write,
{
    for number in 1_i32..=100_i32 {
        let text = match (is_fizz(number), is_buzz(number)) {
            (true, true) => "FizzBuzz".to_owned(),
            (true, false) => "Fizz".to_owned(),
            (false, true) => "Buzz".to_owned(),
            (false, false) => number.to_string(),
        };
        match writeln!(output, "{text}") {
            Err(error) => return Err(error),
            Ok(()) => {}
        }
    }
    return Ok(());
}

#[cfg(test)]
mod tests {
    use super::print_numbers;

    #[test]
    fn numbers_from_1_to_100() {
        let mut output = Vec::new();
        print_numbers(&mut output).unwrap();
        let text = String::from_utf8(output).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 100);
        assert_eq!(lines[..5], ["1", "2", "Fizz", "4", "Buzz"]);
        assert_eq!(lines[14], "FizzBuzz");
        assert_eq!(lines[99], "Buzz");
    }
}
