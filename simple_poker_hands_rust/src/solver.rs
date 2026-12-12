use crate::cards::Card;
use crate::cards::CardStrength;
use crate::poker::Flush;
use crate::poker::FourOfAKind;
use crate::poker::FullHouse;
use crate::poker::HandEnum;
use crate::poker::HighCard;
use crate::poker::Pair;
use crate::poker::Straight;
use crate::poker::StraightFlush;
use crate::poker::ThreeOfAKind;
use crate::poker::TwoPair;

/// All the ranks, in the order of the game: a straight is five ranks in a row.
const STRENGTHS: [CardStrength; 13] = [
    CardStrength::Two,
    CardStrength::Three,
    CardStrength::Four,
    CardStrength::Five,
    CardStrength::Six,
    CardStrength::Seven,
    CardStrength::Eight,
    CardStrength::Nine,
    CardStrength::Ten,
    CardStrength::Jack,
    CardStrength::Queen,
    CardStrength::King,
    CardStrength::Ace,
];

trait CardFilter {
    fn find_same_card(&self, how_many: usize) -> Option<Vec<Card>>;
    fn without(&self, strength: CardStrength) -> Vec<Card>;
}
impl CardFilter for Vec<Card> {
    fn find_same_card(&self, how_many: usize) -> Option<Vec<Card>> {
        if self.len() < how_many {
            return None;
        }

        let mut strengths: Vec<_> = self.iter().map(|card| return card.strength).collect();
        strengths.sort_by(|left, right| return right.cmp(left));
        strengths.dedup();

        for strength in strengths {
            let cards: Self = self
                .iter()
                .filter(|card| return card.strength == strength)
                .copied()
                .collect();
            if cards.len() != how_many {
                continue;
            }

            return Some(cards);
        }

        return None;
    }

    fn without(&self, strength: CardStrength) -> Vec<Card> {
        return self
            .iter()
            .filter(|card| return card.strength != strength)
            .copied()
            .collect();
    }
}

trait HandFinder {
    fn find_high_card(&self) -> Option<HighCard>;
    fn find_pair(&self) -> Option<Pair>;
    fn find_two_pair(&self) -> Option<TwoPair>;
    fn find_three_of_a_kind(&self) -> Option<ThreeOfAKind>;
    fn find_straight(&self) -> Option<Straight>;
    fn find_flush(&self) -> Option<Flush>;
    fn find_full_house(&self) -> Option<FullHouse>;
    fn find_four_of_a_kind(&self) -> Option<FourOfAKind>;
    fn find_straight_flush(&self) -> Option<StraightFlush>;
}
impl HandFinder for Vec<Card> {
    fn find_high_card(&self) -> Option<HighCard> {
        return self
            .iter()
            .max_by_key(|card| return card.strength)
            .map(|card| return HighCard { card: *card });
    }

    fn find_pair(&self) -> Option<Pair> {
        let cards = match self.find_same_card(2).as_deref() {
            Some(&[first, second]) => (first, second),
            None | Some(_) => return None,
        };
        let kicker = match self.without(cards.0.strength).find_high_card() {
            None => return None,
            Some(high_card) => high_card.card,
        };

        return Some(Pair { cards, kicker });
    }

    fn find_two_pair(&self) -> Option<TwoPair> {
        let first = match self.find_pair() {
            None => return None,
            Some(highest) => highest.cards,
        };
        let second = match self.without(first.0.strength).find_pair() {
            None => return None,
            Some(second_highest) => second_highest,
        };

        return Some(TwoPair {
            first,
            kicker: second.kicker,
            second: second.cards,
        });
    }

    fn find_three_of_a_kind(&self) -> Option<ThreeOfAKind> {
        let cards = match self.find_same_card(3).as_deref() {
            Some(&[first, second, third]) => (first, second, third),
            None | Some(_) => return None,
        };
        let kicker = match self.without(cards.0.strength).find_high_card() {
            None => return None,
            Some(high_card) => high_card.card,
        };

        return Some(ThreeOfAKind { cards, kicker });
    }

    fn find_straight(&self) -> Option<Straight> {
        let mut sorted_cards = self.clone();
        sorted_cards.sort_by_key(|card| return card.strength);
        let mut strengths: Vec<_> = sorted_cards
            .iter()
            .map(|card| return card.strength)
            .collect();
        strengths.dedup();

        if strengths.len() != 5 {
            return None;
        }
        let (first, second, third, fourth, fifth) = match sorted_cards.as_slice() {
            &[first, second, third, fourth, fifth, ..] => (first, second, third, fourth, fifth),
            _ => return None,
        };

        // Regular straight: five consecutive ranks
        if STRENGTHS.windows(5).any(|ranks| return ranks == strengths) {
            return Some(Straight {
                cards: (first, second, third, fourth, fifth),
            });
        }

        // Ace-low straight (A-2-3-4-5): ace plays as 1
        let ace_low = [
            CardStrength::Two,
            CardStrength::Three,
            CardStrength::Four,
            CardStrength::Five,
            CardStrength::Ace,
        ];
        if strengths == ace_low {
            return Some(Straight {
                // ace is the last card
                cards: (fifth, first, second, third, fourth),
            });
        }

        return None;
    }

    fn find_flush(&self) -> Option<Flush> {
        let suit = match self.first() {
            None => return None,
            Some(card) => card.suit,
        };
        let same_suit: Self = self
            .iter()
            .filter(|card| return card.suit == suit)
            .copied()
            .collect();

        match same_suit.as_slice() {
            &[first, second, third, fourth, fifth] => {
                return Some(Flush {
                    cards: (first, second, third, fourth, fifth),
                });
            }
            _ => return None,
        }
    }

    fn find_full_house(&self) -> Option<FullHouse> {
        let first = match self.find_three_of_a_kind() {
            None => return None,
            Some(three_of_a_kind) => three_of_a_kind.cards,
        };
        let pair = self.without(first.0.strength).find_same_card(2);

        match pair.as_deref() {
            Some(&[fourth, fifth]) => {
                return Some(FullHouse {
                    first,
                    second: (fourth, fifth),
                });
            }
            None | Some(_) => return None,
        }
    }

    fn find_four_of_a_kind(&self) -> Option<FourOfAKind> {
        let cards = match self.find_same_card(4).as_deref() {
            Some(&[first, second, third, fourth]) => (first, second, third, fourth),
            None | Some(_) => return None,
        };
        let kicker = match self.without(cards.0.strength).find_high_card() {
            None => return None,
            Some(high_card) => high_card.card,
        };

        return Some(FourOfAKind { cards, kicker });
    }

    fn find_straight_flush(&self) -> Option<StraightFlush> {
        let straight = match self.find_straight() {
            None => return None,
            Some(straight) => straight,
        };
        if self.find_flush().is_none() {
            return None;
        }

        return Some(StraightFlush {
            cards: straight.cards,
        });
    }
}

pub trait Solver {
    fn solve(&self) -> Option<HandEnum>;
}
impl Solver for Vec<Card> {
    fn solve(&self) -> Option<HandEnum> {
        return self
            .find_straight_flush()
            .map(HandEnum::StraightFlush)
            .or_else(|| return self.find_four_of_a_kind().map(HandEnum::FourOfAKind))
            .or_else(|| return self.find_full_house().map(HandEnum::FullHouse))
            .or_else(|| return self.find_flush().map(HandEnum::Flush))
            .or_else(|| return self.find_straight().map(HandEnum::Straight))
            .or_else(|| return self.find_three_of_a_kind().map(HandEnum::ThreeOfAKind))
            .or_else(|| return self.find_two_pair().map(HandEnum::TwoPair))
            .or_else(|| return self.find_pair().map(HandEnum::Pair))
            .or_else(|| return self.find_high_card().map(HandEnum::HighCard));
    }
}

#[cfg(test)]
mod tests {
    use crate::cards::Card;
    use crate::fixture::fixture_flush;
    use crate::fixture::fixture_flush_result;
    use crate::fixture::fixture_four_of_a_kind;
    use crate::fixture::fixture_four_of_a_kind_result;
    use crate::fixture::fixture_full_house;
    use crate::fixture::fixture_full_house_result;
    use crate::fixture::fixture_high_card;
    use crate::fixture::fixture_high_card_result;
    use crate::fixture::fixture_pair;
    use crate::fixture::fixture_pair_result;
    use crate::fixture::fixture_straight;
    use crate::fixture::fixture_straight_flush;
    use crate::fixture::fixture_straight_flush_result;
    use crate::fixture::fixture_straight_result;
    use crate::fixture::fixture_three_of_a_kind;
    use crate::fixture::fixture_three_of_a_kind_result;
    use crate::fixture::fixture_two_pair;
    use crate::fixture::fixture_two_pair_result;
    use crate::poker::HandEnum;
    use crate::solver::HandFinder;
    use crate::solver::Solver;
    use rstest::rstest;

    #[test]
    fn find_high_card() {
        let actual = HandFinder::find_high_card(&fixture_high_card());
        let expected = Some(fixture_high_card_result());
        assert_eq!(actual, expected);
    }
    #[test]
    fn find_pair() {
        let actual = HandFinder::find_pair(&fixture_pair());
        let expected = Some(fixture_pair_result());
        assert_eq!(actual, expected);
    }
    #[test]
    fn find_two_pair() {
        let actual = HandFinder::find_two_pair(&fixture_two_pair());
        let expected = Some(fixture_two_pair_result());
        assert_eq!(actual, expected);
    }
    #[test]
    fn find_three_of_a_kind() {
        let actual = HandFinder::find_three_of_a_kind(&fixture_three_of_a_kind());
        let expected = Some(fixture_three_of_a_kind_result());
        assert_eq!(actual, expected);
    }
    #[test]
    fn find_straight() {
        let actual = HandFinder::find_straight(&fixture_straight());
        let expected = Some(fixture_straight_result());
        assert_eq!(actual, expected);
    }

    #[test]
    fn find_ace_low_straight() {
        use crate::cards::{Card, CardStrength, CardSuit};
        let cards = vec![
            Card {
                strength: CardStrength::Ace,
                suit: CardSuit::Spade,
            },
            Card {
                strength: CardStrength::Two,
                suit: CardSuit::Heart,
            },
            Card {
                strength: CardStrength::Three,
                suit: CardSuit::Diamond,
            },
            Card {
                strength: CardStrength::Four,
                suit: CardSuit::Club,
            },
            Card {
                strength: CardStrength::Five,
                suit: CardSuit::Spade,
            },
        ];
        let result = HandFinder::find_straight(&cards);
        assert!(result.is_some());
        let straight = result.unwrap();
        // Ace is reordered to front
        assert_eq!(straight.cards.0.strength, CardStrength::Ace);
        assert_eq!(straight.cards.1.strength, CardStrength::Two);
        assert_eq!(straight.cards.4.strength, CardStrength::Five);
    }
    #[test]
    fn find_flush() {
        let actual = HandFinder::find_flush(&fixture_flush());
        let expected = Some(fixture_flush_result());
        assert_eq!(actual, expected);
    }
    #[test]
    fn find_full_house() {
        let actual = HandFinder::find_full_house(&fixture_full_house());
        let expected = Some(fixture_full_house_result());
        assert_eq!(actual, expected);
    }
    #[test]
    fn find_four_of_a_kind() {
        let actual = HandFinder::find_four_of_a_kind(&fixture_four_of_a_kind());
        let expected = Some(fixture_four_of_a_kind_result());
        assert_eq!(actual, expected);
    }
    #[test]
    fn find_straight_flush() {
        let actual = HandFinder::find_straight_flush(&fixture_straight_flush());
        let expected = Some(fixture_straight_flush_result());
        assert_eq!(actual, expected);
    }

    #[rstest]
    #[case(fixture_high_card(), HandEnum::HighCard(fixture_high_card_result()))]
    #[case(fixture_pair(), HandEnum::Pair(fixture_pair_result()))]
    #[case(fixture_two_pair(), HandEnum::TwoPair(fixture_two_pair_result()))]
    #[case(
        fixture_three_of_a_kind(),
        HandEnum::ThreeOfAKind(fixture_three_of_a_kind_result())
    )]
    #[case(fixture_straight(), HandEnum::Straight(fixture_straight_result()))]
    #[case(fixture_flush(), HandEnum::Flush(fixture_flush_result()))]
    #[case(fixture_full_house(), HandEnum::FullHouse(fixture_full_house_result()))]
    #[case(
        fixture_four_of_a_kind(),
        HandEnum::FourOfAKind(fixture_four_of_a_kind_result())
    )]
    #[case(
        fixture_straight_flush(),
        HandEnum::StraightFlush(fixture_straight_flush_result())
    )]
    fn solver(#[case] input: Vec<Card>, #[case] expected: HandEnum) {
        let actual = Solver::solve(&input);
        let expected = Some(expected);
        assert_eq!(actual, expected);
    }
}
