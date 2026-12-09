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
      if let Some(pipe) = line.find("|"){
        let (sector,seq) = line.split_at(pipe); 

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
            "ALPHA"|"DELTA"|"GAMMA"|"OMEGA" => val,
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
        let line_split: Vec<&str> = line.split(" ").collect();
        if line_split.len() > 3 || line_split.len() < 3{
          return Err("Invalid Line: spaces split");
        }  
        let csv_values:&str = line_split.get(1).unwrap();
        let csv_values_split:Vec<&str> = csv_values.split(",").collect();
        for csv_val in csv_values_split.iter(){
          match csv_val.parse::<u32>() {
            Ok(csv_val_u32) => {
                frame.readings.push(csv_val_u32);
              }
            _ => continue,
        }  
        }
        let checksum = line_split.get(2).unwrap();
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
  Ok(0)
}

fn main() -> Result<(), &'static str> {
    println!("Part 1: {}", solve_part1(INPUT)?);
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
