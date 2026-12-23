//! What is a clue worth? Take two groups, keep the ones where the clue says yes, and count again.

/// How many of a group are left, if the clue says yes `yes` times out of `of`? Whole numbers only: what is left over is thrown away.
pub fn keep(group: usize, yes: usize, of: usize) -> usize {
    group * yes / of
}

/// Print how many are left together, how many of them are what we look for, and how many that makes out of 100.
pub fn show(clue: &str, good: usize, other: usize) {
    let all = good + other;
    println!("{clue}: {good} of {all}, that's {} percent", good * 100 / all);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dog() {
        assert_eq!((keep(10, 9, 10), keep(90, 2, 10)), (9, 18));
        assert_eq!(9 * 100 / 27, 33);
    }

    #[test]
    fn the_messages() {
        assert_eq!((keep(300, 8, 10), keep(700, 1, 100)), (240, 7));
        assert_eq!(240 * 100 / 247, 97);
        assert_eq!((keep(300, 6, 10), keep(700, 6, 10)), (180, 420));
        assert_eq!(180 * 100 / 600, 30); // the same 30 as at the start
    }

    #[test]
    fn the_gate_helps_and_the_second_ear_does_not() {
        assert_eq!((keep(9, 2, 3), keep(18, 1, 6)), (6, 3));
        assert_eq!((keep(9, 9, 9), keep(18, 18, 18)), (9, 18));
        assert_eq!((keep(9, 9, 10), keep(18, 2, 10)), (8, 3)); // the mistake
    }

    /// The answers to 28.Y1 and 28.Y2.
    #[test]
    fn your_turn() {
        assert_eq!((keep(20, 3, 4), keep(80, 1, 4)), (15, 20));
        assert_eq!((keep(50, 9, 10), keep(50, 2, 10)), (45, 10));
        assert_eq!(45 * 100 / 55, 81);
    }
}
