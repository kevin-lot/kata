const ALL_PINS: u16 = 10;
const MAX_TRIES: usize = 10;

#[derive(Debug, Default)]
pub struct Game {
    rolls: Vec<u16>,
}

impl Game {
    #[must_use]
    pub fn get_score(&self) -> u16 {
        let mut result = 0_u16;
        let mut rolls = self.rolls.as_slice();

        for _ in 1..=MAX_TRIES {
            let (frame_rolls, scored_rolls) = match rolls {
                [ALL_PINS, ..] => (1, 3),
                [first, second, ..] if is_spare(*first, *second) => (2, 3),
                _ => (2, 2),
            };
            result = rolls
                .iter()
                .take(scored_rolls)
                .fold(result, |total, pins| return total.saturating_add(*pins));
            rolls = rolls.get(frame_rolls..).unwrap_or_default();
        }

        return result;
    }

    #[must_use]
    pub const fn new() -> Self {
        return Self { rolls: Vec::new() };
    }

    /// # Errors
    /// Fails when the game is complete, or when fewer pins are standing.
    pub fn roll(&mut self, value: u16) -> Result<(), &'static str> {
        let frame = self.frame_10_state();
        if !frame.accepts_next() {
            return Err("You cannot play too much!");
        }
        if value > frame.standing_pins() {
            return Err("You cannot knock down more pins than there are!");
        }

        self.rolls.push(value);
        return Ok(());
    }

    fn frame_10_state(&self) -> Frame10<'_> {
        let mut rolls = self.rolls.as_slice();
        for _ in 1..MAX_TRIES {
            match rolls {
                [ALL_PINS, rest @ ..] | [_, _, rest @ ..] => rolls = rest,
                [] | [_] => return Frame10::NotReached(rolls),
            }
        }
        return Frame10::InProgress(rolls);
    }
}

enum Frame10<'rolls> {
    InProgress(&'rolls [u16]),
    /// The rolls of the current frame.
    NotReached(&'rolls [u16]),
}

impl Frame10<'_> {
    const fn accepts_next(&self) -> bool {
        match self {
            Self::InProgress([] | [_]) | Self::NotReached(_) => return true,
            Self::InProgress([first, second]) => {
                return *first == ALL_PINS || is_spare(*first, *second);
            }
            Self::InProgress(_) => return false,
        }
    }

    /// The pins of the next roll. A strike or a spare in the tenth frame gives ten new pins.
    const fn standing_pins(&self) -> u16 {
        match self {
            Self::InProgress([ALL_PINS, first] | [first]) | Self::NotReached([first])
                if *first < ALL_PINS =>
            {
                return ALL_PINS.saturating_sub(*first);
            }
            Self::InProgress(_) | Self::NotReached(_) => return ALL_PINS,
        }
    }
}

const fn is_spare(first: u16, second: u16) -> bool {
    return matches!(first.checked_add(second), Some(ALL_PINS));
}

#[cfg(test)]
mod tests {
    use crate::Game;

    #[test]
    fn classic_score() {
        let mut game = Game::new();
        for _ in 1_u8..=20 {
            game.roll(1).unwrap();
        }
        assert_eq!(game.get_score(), 20);
    }

    #[test]
    fn impossible_rolls_are_refused() {
        let mut game = Game::new();
        assert!(game.roll(11).is_err());
        game.roll(5).unwrap();
        assert!(game.roll(6).is_err());
        game.roll(5).unwrap();
        assert_eq!(game.rolls, [5, 5]);
    }

    #[test]
    fn impossible_rolls_are_refused_at_last() {
        let mut game = Game::new();
        for _ in 1_u8..=18 {
            game.roll(0).unwrap();
        }
        game.roll(10).unwrap();
        game.roll(3).unwrap();
        assert!(game.roll(8).is_err());
        game.roll(7).unwrap();
        assert_eq!(game.get_score(), 20);
    }

    #[test]
    fn max_score() {
        let mut game = Game::new();
        for _ in 1_u8..=10 {
            game.roll(10).unwrap();
        }
        game.roll(10).unwrap();
        game.roll(10).unwrap();

        assert_eq!(game.get_score(), 300);
    }

    #[test]
    fn null_score() {
        let mut game = Game::new();
        for _ in 1_u8..=20 {
            game.roll(0).unwrap();
        }
        assert_eq!(game.get_score(), 0);
    }

    #[test]
    fn number_of_frames_20() {
        let mut game = Game::new();
        for _ in 1_u8..=20 {
            game.roll(1).unwrap();
        }
        assert_eq!(game.rolls.len(), 20);
    }

    #[test]
    fn number_of_frames_21() {
        let mut game = Game::new();
        for _ in 1_u8..=20 {
            game.roll(1).unwrap();
        }
        assert!(game.roll(1).is_err());
    }

    #[test]
    fn number_of_frames_with_spare_at_last() {
        let mut game = Game::new();
        for _ in 1_u8..=18 {
            game.roll(0).unwrap();
        }
        game.roll(7).unwrap();
        game.roll(3).unwrap();
        game.roll(1).unwrap();

        // not include in rolls
        assert!(game.roll(1).is_err());
    }

    #[test]
    fn number_of_frames_with_strike_at_last() {
        let mut game = Game::new();
        for _ in 1_u8..=18 {
            game.roll(0).unwrap();
        }
        game.roll(10).unwrap();
        game.roll(3).unwrap();
        game.roll(1).unwrap();

        // not include in rolls
        assert!(game.roll(1).is_err());
    }

    #[test]
    fn spare_score() {
        let mut game = Game::new();
        game.roll(5).unwrap();
        game.roll(5).unwrap();
        game.roll(3).unwrap();
        game.roll(1).unwrap();
        assert_eq!(game.get_score(), 17);
    }

    #[test]
    fn strike_score() {
        let mut game = Game::new();
        game.roll(10).unwrap();
        game.roll(3).unwrap();
        game.roll(1).unwrap();
        assert_eq!(game.get_score(), 18);
    }

    #[test]
    fn with_extra_ball_score_from_spare() {
        let mut game = Game::new();
        for _ in 1_u8..=18 {
            game.roll(0).unwrap();
        }
        game.roll(5).unwrap();
        game.roll(5).unwrap();
        game.roll(3).unwrap();

        assert_eq!(game.get_score(), 13);
    }

    #[test]
    fn with_extra_balls_score_from_strike() {
        let mut game = Game::new();
        for _ in 1_u8..=18 {
            game.roll(0).unwrap();
        }
        game.roll(10).unwrap();
        game.roll(3).unwrap();
        game.roll(3).unwrap();

        assert_eq!(game.get_score(), 16);
    }
}
