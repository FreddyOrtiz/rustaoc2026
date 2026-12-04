use std::str::FromStr;

const INPUT: &str = "\
ADD 25
SHL 3
XOR 77
ADD -19
SHL 2
NOP
XOR 255
ADD 104
SHL 4
XOR 1024
ADD -512
SHL 1
XOR 42
ADD 19";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Instruction {
    Add(i64),
    Xor(i64),
    Shl(u32),
    Nop,
}

impl FromStr for Instruction {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
      let instructions:Vec<&str> = s.split_ascii_whitespace().collect();
      if (instructions.len()> 2 || instructions.len() < 2) && !instructions.contains(&"NOP"){
        return Err("Invalid Instruction");
      }
      let mut inst = "";
      let mut val= "";
      if instructions.contains(&"NOP"){
        inst = "NOP"
      }
      else{
        let [x,y] = instructions.as_slice() else{
          return Err("Invalid instruction")
        };
        inst = x;
        val = y;
      }
      let mut parsed_val:i64 = 0;
      if inst != "NOP" {
        match val.parse::<i64>(){ 
          Ok(val) => parsed_val = val,
          Err(_) => return Err("Unable to parse number")
        }
      }

      match inst {
        "ADD" =>return Ok(Instruction::Add(parsed_val)),
        "SHL" =>return Ok(Instruction::Shl(parsed_val as u32)),
        "XOR" =>return Ok(Instruction::Xor(parsed_val)),
        "NOP" =>return Ok(Instruction::Nop),
        _ => return Err("Invalid Instruction")
      };
    }
}

fn solve_part1(input: &str) -> Result<i64, &'static str> {
  let mut  total:i64 = 0;
  for string in input.split('\n').into_iter(){
    match Instruction::from_str(string).unwrap(){
      Instruction::Add(val) => total+=val,
      Instruction::Shl(val) => total<<=val,
      Instruction::Xor(val) => total^=val,
      _ => continue 
    }
  }
  
  Ok(total)
}

fn solve_part2(input:&str) -> i64{
  let mut total:i64 = 0;
  let mut instructions: Vec<Instruction> = Vec::new();
  for string in input.split('\n').into_iter(){
    match Instruction::from_str(string){
      Ok(val) => instructions.push(val),
      _ => continue
    }
  }
  let mut inst_iter =VmIter::new(instructions.into_iter(),0);
  while let Some(acc) = inst_iter.next(){
    if acc > 0 && acc % 3 == 0 {
      total += acc;
    }
  }
  total
  
}

struct VmIter<I> {
    instructions: I,
    acc: i64,
}

impl<I> VmIter<I>{
  fn new(instructions:I,acc:i64) -> Self{
    VmIter{instructions,acc}
  }
}

impl<I> Iterator for VmIter<I>
where
    I: Iterator<Item = Instruction>,
{
    type Item = i64;

    fn next(&mut self) -> Option<Self::Item> {
      if let Some(inst) = self.instructions.next(){
        match inst{
          Instruction::Add(val) => self.acc+=val,
          Instruction::Shl(val) => self.acc<<=val,
          Instruction::Xor(val) => self.acc^=val,
          _ => self.acc+=0
        }
      }
      else{
        return None;
      }
      Some(self.acc)

    }
}



fn main() -> Result<(), &'static str> {
    println!("Part 1: {}", solve_part1(INPUT)?);
    println!("Part 2: {}",solve_part2(INPUT));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
ADD 10
SHL 2
XOR 15
NOP
ADD -7";

    #[test]
    fn test_example() {
        assert_eq!(solve_part1(EXAMPLE), Ok(32));
    }
}
