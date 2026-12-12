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
    for number in 0_i32..=100_i32 {
        let text = match (is_fizz(number), is_buzz(number)) {
            (true, true) => "FizzBuzz".to_owned(),
            (true, false) => "Fizz".to_owned(),
            (false, true) => "Buzz".to_owned(),
            (false, false) => number.to_string(),
        };
        if let Err(error) = writeln!(output, "{text}") {
            return Err(error);
        }
    }
    return Ok(());
}
