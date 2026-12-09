use std::{collections::{HashMap, HashSet}, slice::Windows};

const INPUT: &str = "\
[SECTOR:ALPHA|SEQ:12] 40,85,110,35 #0E
[SECTOR:DELTA|SEQ:19] 90,90,80 #04
[SECTOR:GAMMA|SEQ:7] 120,140,60,10 #4A
[SECTOR:ALPHA|SEQ:25] 30,45,50 #7D
[SECTOR:GAMMA|SEQ:14] 200,80,40 #3F
[SECTOR:ALPHA|SEQ:9] 75,125,95 #27
[SECTOR:OMEGA|SEQ:30] 150,150 #2C
[SECTOR:GAMMA|SEQ:18] 65,115,130,20 #4A
[SECTOR:ALPHA|SEQ:21] 95,105,110 #36
[SECTOR:GAMMA|SEQ:11] 50,70,90,85 #27";

#[derive(Debug, Clone, PartialEq, Eq)]
struct Frame<'a> {
    sector: &'a str,
    seq: u32,
    readings: Vec<u32>,
    checksum: u8,
}

impl<'a> Frame<'a> {
    fn parse(line: &'a str) -> Result<Self, &'static str> {
      let mut frame = Frame{sector:"",seq:0,readings:Vec::new(),checksum:0};
      let line_split:Vec<&str> = line.split(']').collect();
      if line_split.is_empty() || line_split.len() < 2{
        return Err("Invalid Line: line empty")
      }
      let sct = line_split.get(0).unwrap();
      if let Some(pipe) = sct.find("|"){
        let (sector,seq) = sct.split_at(pipe); 

        if sector.is_empty() || seq.is_empty(){
          return Err("Invalid line:sector or seq is missing");
        }

        if let Some(colon) = sector.find(":"){
          let (key,val) = sector.split_at(colon+1);
          if key.is_empty() || val.is_empty(){
            return Err("Invalid Line: sector_key or value missing");
          }
          println!("val: {}",val);
          let sector_name = match val{
            "ALPHA"|"BETA"|"DELTA"|"GAMMA"|"OMEGA" => val,
            _ => return Err("Invalid line: invalid sector")
          };
          frame.sector = sector_name;
        }else{
          return Err("Invalid Line: missing pipe");
        }

        if let Some(colon) = seq.find(":"){
          let (key,val) = seq.split_at(colon+1);
          if key.is_empty() || val.is_empty(){
            return Err("Invalid line: seq_key or value missing");
          }
          println!("u32 val:{val}");
          let seq_num:u32 = match val.parse(){
            Ok(val) => val,
            Err(_) => return Err("Invalid line: unable to parse value into u32")
          }; 
         
          frame.seq = seq_num;

        }else{
          return Err("Invalid line: missing colon in seq");
        }
        let vals = line_split.get(1).unwrap();
        let lin_split: Vec<&str> = vals.split(" ").collect();
        if lin_split.len() > 3 || lin_split.len() < 3{
          return Err("Invalid Line: spaces split");
        }  
        let csv_values:&str = lin_split.get(1).unwrap();
        let csv_values_split:Vec<&str> = csv_values.split(",").collect();
        for csv_val in csv_values_split.iter(){
          match csv_val.parse::<u32>() {
            Ok(csv_val_u32) => {
                frame.readings.push(csv_val_u32);
              }
            _ => continue,
        }  
        }
        let checksum = lin_split.get(2).unwrap();
        if let Some(pos) = checksum.find("#"){
          if let Ok(check_val) = u8::from_str_radix(&checksum[pos+1..],16){
            frame.checksum = check_val;
          }else{
            return Err("Invalid line: parsing to u8 error");
          }  
        
        }
        else{
          return Err("Invalid line: did not find #");
        }
      }else{
        return Err("Invalid line");
      }
      Ok(frame)
    }

    fn is_valid(&self) -> bool {
        let sum: u32 = self.readings.iter().sum();
        (sum % 256) as u8 == self.checksum
    }
}

fn solve_part1(input: &str) -> Result<u64, &'static str> {
    let frames: Vec<Frame<'_>> = input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(Frame::parse)
        .collect::<Result<_, _>>()?;

  println!("Frames:{:?}",frames);
  let mut total:u64 = 0;
  for frame in frames{
    if frame.is_valid(){
      match frame.sector{
        "ALPHA" | "GAMMA" => total = total + ((frame.seq * frame.readings.iter().max().unwrap()) as u64),
        _ => continue
      }
    }
  }
  Ok(total)
}
fn solve_part2(input: &str) -> Result<u64, &'static str> {
    let valid_frames: Vec<Frame<'_>> = input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(Frame::parse)
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .filter(Frame::is_valid)
        .collect();
  let mut scores = 0;
  let mut avgs: Vec<(u32,u32)> = Vec::new();
  for frame in valid_frames{
    let avg = frame.readings.iter().sum::<u32>() / frame.readings.len() as u32;
    avgs.push((frame.seq,avg));
  }

  scores =avgs 
      .windows(3) // yields `&[(u32, u32)]` of length 3
      .filter(|w| w[0].1 < w[1].1 && w[1].1 < w[2].1 && (w[0].1 + w[1].1 + w[2].1) >= 250)
      .map(|w| u64::from(w[2].0) * u64::from(w[2].1 - w[0].1))
      .sum();
  Ok(scores)
}

fn main() -> Result<(), &'static str> {
    println!("Part 1: {}", solve_part1(INPUT)?);
    println!("Part 2: {}", solve_part2(INPUT)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
[SECTOR:ALPHA|SEQ:10] 100,150,20 #0E
[SECTOR:BETA|SEQ:20] 50,50 #64
[SECTOR:GAMMA|SEQ:5] 200,100 #2C
[SECTOR:ALPHA|SEQ:8] 10,20 #FF";

    #[test]
    fn test_example() {
        assert_eq!(solve_part1(EXAMPLE), Ok(2500));
    }
}
