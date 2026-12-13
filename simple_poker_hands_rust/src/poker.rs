use crate::cards::Card;

type Kicker = Card;

#[derive(Debug, PartialEq, Eq)]
pub enum HandEnum {
    HighCard(HighCard),
    Pair(Pair),
    TwoPair(TwoPair),
    ThreeOfAKind(ThreeOfAKind),
    Straight(Straight),
    Flush(Flush),
    FullHouse(FullHouse),
    FourOfAKind(FourOfAKind),
    StraightFlush(StraightFlush),
}

#[derive(Debug, PartialEq, Eq)]
pub struct HighCard {
    pub card: Card,
}
#[derive(Debug, PartialEq, Eq)]
pub struct Pair {
    pub cards: (Card, Card),
    pub kicker: Kicker,
}
#[derive(Debug, PartialEq, Eq)]
pub struct TwoPair {
    pub first: (Card, Card),
    pub kicker: Kicker,
    pub second: (Card, Card),
}
#[derive(Debug, PartialEq, Eq)]
pub struct ThreeOfAKind {
    pub cards: (Card, Card, Card),
    pub kicker: Kicker,
}
#[derive(Debug, PartialEq, Eq)]
pub struct Straight {
    pub cards: (Card, Card, Card, Card, Card),
}
#[derive(Debug, PartialEq, Eq)]
pub struct Flush {
    pub cards: (Card, Card, Card, Card, Card),
}
#[derive(Debug, PartialEq, Eq)]
pub struct FullHouse {
    pub first: (Card, Card, Card),
    pub second: (Card, Card),
}
#[derive(Debug, PartialEq, Eq)]
pub struct FourOfAKind {
    pub cards: (Card, Card, Card, Card),
    pub kicker: Kicker,
}
#[derive(Debug, PartialEq, Eq)]
pub struct StraightFlush {
    pub cards: (Card, Card, Card, Card, Card),
}
