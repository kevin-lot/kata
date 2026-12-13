#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Rock {
    pub x: usize,
    pub y: usize,
}
impl Rock {
    pub(crate) const fn new(x: usize, y: usize) -> Self {
        return Self { x, y };
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Planet {
    size: (usize, usize),
    rocks: Vec<Rock>,
}
impl Planet {
    pub(crate) const fn new(size: (usize, usize), rocks: Vec<Rock>) -> Self {
        return Self { size, rocks };
    }
    pub(crate) fn get_rocks(&self) -> &[Rock] {
        return &self.rocks;
    }
    pub(crate) const fn get_size(&self) -> (usize, usize) {
        return self.size;
    }
}
