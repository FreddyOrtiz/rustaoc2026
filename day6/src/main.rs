use std::str::FromStr;

const INPUT: &str = "\
clock_01: cycle=13, offset=7
clock_02: cycle=17, offset=11
clock_03: cycle=19, offset=3
clock_04: cycle=23, offset=19
clock_05: cycle=29, offset=5";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Clock {
    cycle: u64,
    offset: u64,
}

impl FromStr for Clock {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
      let clock_vec:Vec<&str> = s.split(':').collect();
      if clock_vec.len() == 1 || clock_vec.len() > 2{
        return Err("Incorrect format");
      }
      let info_str = clock_vec[1];
      let info_str_vec:Vec<&str> = info_str.split(',').collect(); if info_str_vec.len() == 1 || info_str_vec.len() > 2{
        return Err("Incorrect format");
      }
      let cycle_str:String = info_str_vec[0].chars().filter(|x|x.is_ascii_digit()).collect::<String>().to_string();
      let cycle:u64 = cycle_str.parse().unwrap();
      let offset_str:String = info_str_vec[1].chars().filter(|x|x.is_ascii_digit()).collect::<String>().to_string();
      let offset:u64 = offset_str.parse().unwrap();
      Ok(Clock{cycle,offset})
    }
}
fn solve_part1(input: &str) -> Result<u64, &'static str> {
    let clocks: Vec<Clock> = input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::parse)
        .collect::<Result<_, _>>()?;

  println!("Clocks:{:?}",clocks);
  let mut candidates:Vec<u64> = Vec::new();
  for t in 2..=6000000{
    let all_mod = clocks.iter().all(|x| t%x.cycle == x.offset);
    if all_mod{
      candidates.push(t);
      break;
    }
  }
  println!("Candidates:{:?}",candidates);
  let min = candidates.iter().min().copied().unwrap_or(0);
  Ok(min)
}

const INPUT_TWO:&str ="\
osc_01: cycle=12, delay=5
osc_02: cycle=18, delay=11
osc_03: cycle=20, delay=13
osc_04: cycle=28, delay=21
osc_05: cycle=45, delay=38";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ClockDelay {
    cycle: u64,
    delay: u64,
}

impl FromStr for ClockDelay {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
      let clock_vec:Vec<&str> = s.split(':').collect();
      if clock_vec.len() == 1 || clock_vec.len() > 2{
        return Err("Incorrect format");
      }
      let info_str = clock_vec[1];
      let info_str_vec:Vec<&str> = info_str.split(',').collect(); if info_str_vec.len() == 1 || info_str_vec.len() > 2{
        return Err("Incorrect format");
      }
      let cycle_str:String = info_str_vec[0].chars().filter(|x|x.is_ascii_digit()).collect::<String>().to_string();
      let cycle:u64 = cycle_str.parse().unwrap();
      let delay_str:String = info_str_vec[1].chars().filter(|x|x.is_ascii_digit()).collect::<String>().to_string();
      let delay:u64 = delay_str.parse().unwrap();
      Ok(ClockDelay{cycle,delay})
    }
}
fn solve_part2(input: &str) -> Result<u64, &'static str> {
    let clocks: Vec<ClockDelay> = input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::parse)
        .collect::<Result<_, _>>()?;

  println!("Clocks:{:?}",clocks);
  let mut candidates:Vec<u64> = Vec::new();
  for t in 2..=6000000{
    let all_mod = clocks.iter().all(|x| (t+x.delay)%x.cycle == 0);
    if all_mod{
      candidates.push(t);
      break;
    }
  }
  println!("Candidates:{:?}",candidates);
  let min = candidates.iter().min().copied().unwrap_or(0);
  Ok(min)
}
fn main() -> Result<(), &'static str> {
    println!("Part 1: {}", solve_part1(INPUT)?);
    println!("Part 2: {}", solve_part2(INPUT_TWO)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
clock_A: cycle=3, offset=2
clock_B: cycle=5, offset=3
clock_C: cycle=7, offset=2";

    const EXAMPLE_TWO:&str = "\
osc_A: cycle=6, delay=2
osc_B: cycle=10, delay=6
osc_C: cycle=15, delay=11";
                              
    #[test]
    fn test_example() {
        assert_eq!(solve_part1(EXAMPLE), Ok(23));
        assert_eq!(solve_part2(EXAMPLE_TWO),Ok(4));
    }
}
