//! The random numbers of the game. They are those of the C library of Linux, on every system, so that
//! the recordings of the C game can be played everywhere.

const NUMBERS: usize = 31;

const DISTANCE: usize = 3;

pub struct Random {
    last: [u32; NUMBERS], // a ring of the last sums
    next: usize,
}

impl Random {
    /// The same seed is followed by the same numbers.
    pub fn new(seed: u32) -> Random {
        const SKIPPED: usize = 310;
        let mut last = [seed.max(1); NUMBERS];
        for i in 1..NUMBERS {
            let product = 16807 * last[i - 1] as i32 as i64 % 0x7FFF_FFFF;
            last[i] = (if product < 0 { product + 0x7FFF_FFFF } else { product }) as u32;
        }
        let mut random = Random { last, next: DISTANCE };
        (0..SKIPPED).for_each(|_| _ = random.number());
        random
    }

    /// From 0 to 0x7FFFFFFF.
    pub fn number(&mut self) -> i32 {
        let sum = self.last[self.next].wrapping_add(self.last[(self.next + NUMBERS - DISTANCE) % NUMBERS]);
        self.last[self.next] = sum;
        self.next = (self.next + 1) % NUMBERS;
        (sum >> 1) as i32
    }

    /// From 0 to 32767, like those of Windows.
    pub fn next_15_bits(&mut self) -> i32 {
        self.number() >> 8 & 0x7FFF
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_numbers_are_those_of_the_c_library() {
        // What srand(seed), two calls of rand(), a thousand that do not count and another one give.
        let some = |seed| {
            let mut random = Random::new(seed);
            let first = [random.number(), random.number()];
            (0..1000).for_each(|_| _ = random.number());
            (first, random.number())
        };
        assert_eq!(some(1), ([1804289383, 846930886], 1539942439));
        assert_eq!(some(0), some(1));
        assert_eq!(some(12345), ([383100999, 858300821], 750928609));
        assert_eq!(some(0x8000_0001), ([1081815585, 5219348], 1595991402));
        assert_eq!(some(u32::MAX), ([254925627, 1205188300], 792963328));
    }
}
