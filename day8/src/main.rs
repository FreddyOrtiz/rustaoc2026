const INPUT: &str = "\
abacabad
xyxzwxyx
aabbccaa
mnoponom
qrstsrq
abccbaab
zzxxyyzz
pqpqrpqr
lmnmlnml
dedefefe";

fn is_valid_packet(s: &str) -> bool {
    let bytes = s.as_bytes();
    let mut alpha_count:[u8;26] = [0u8;26];

    //counting characters in s
    for b in s.as_bytes(){
      alpha_count[(b-b'a') as usize] += 1;
    }
    let under_max_freq = alpha_count.iter().all(|x| *x <= 3 as u8);
    let is_palindrome = bytes.windows(3).any(|x| x[0] == x[2]);
    let no_multiples = !bytes.windows(3).any(|w| w[0] == w[1] && w[1] == w[2]);
    println!("Max_freq:{under_max_freq};Palindrome:{is_palindrome};Multiples:{no_multiples}");
    under_max_freq && is_palindrome && no_multiples
}

fn solve_part1(input: &str) -> usize {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && is_valid_packet(l))
        .count()
}

fn main() {
    println!("Part 1: {}", solve_part1(INPUT));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
abacaba
aabbccdd
xyxzzzy
abacabd";

    #[test]
    fn test_example() {
        assert_eq!(solve_part1(EXAMPLE), 1);
    }
}
