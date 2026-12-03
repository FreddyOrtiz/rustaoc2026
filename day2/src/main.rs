use std::collections::HashMap;

const INPUT: &str = "node=r1,val=120,status=OK;val=-45,node=r2;node=r3,val=80,status=CORRUPT;node=r1,val=10,val=35;status=WARN,node=r4,val=210;node=r5,val=999999999999;node=r2,status=OK,val=-15;val=50,status=OK;node=r6,val=0,status=CORRUPT,status=OK;node=r3,val=75,val=-25,status=OK;node=r7,val=300;node=r8,val=invalid,val=60";

#[derive(Debug, Clone, Copy)]
struct Record<'a> {
    node: &'a str,
    val: i32,
}

fn parse_records(input: &str) -> Vec<Record<'_>> {
  let mut records: Vec<Record<'_>> = Vec::new();
  let info: Vec<Vec<&str>> = input.split(';').map(|x|x.split(',').collect()).collect();
  for data in info{
    let mut value:i32 = 0;
    let mut node:&str = "";
    let mut status: &str = "";
    for i in data{

      if let Some((key,val)) = i.split_once('='){
        if key == "val"{
          if val.chars().all(|d| d.is_ascii_digit() || d == '-'){
            match val.parse(){
              Ok(val) => value = val,
              Err(_) => value = 0
            }  
          }
        }else if key == "node"{
          node = val;
        }else if key == "status"{
          status = val;
        }

      }
    } 
    if node != "" && (status == "WARN" || status == "OK" || status == ""){
      let record = Record{node,val:value};
      records.push(record);
    }
  }
  records
}

fn solve_part1(input: &str) -> i64 {
    parse_records(input)
        .into_iter()
        .map(|rec| i64::from(rec.val))
        .sum()
}

fn solve_part2(input:&str) -> i64{
  let mut record_map:HashMap<&str,Vec<i32>> = HashMap::new();
  let records = parse_records(input);
  let mut max_range = 0;
  let mut score = 0;
  for record in records{
    let values: Vec<i32> = Vec::new();
    let entry = record_map.entry(record.node).or_insert(values);
    entry.push(record.val);
  }
  
  for val in record_map.values(){
    if val.len() >= 2{
      let min = val.iter().min().unwrap();
      let max = val.iter().max().unwrap();
      let range = max - min; 
      if range > max_range{
        max_range = range;
        score = range * val.len() as i32;
      }

    }
  }
  score as i64
}

fn main() {
    println!("Part 1: {}", solve_part1(INPUT));
    println!("Part 2: {}", solve_part2(INPUT));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "node=alpha,val=42,status=OK;node=beta,val=bad;val=-10,node=gamma;node=delta,val=100,status=CORRUPT;node=alpha,val=5,val=15";

    #[test]
    fn test_example() {
        assert_eq!(solve_part1(EXAMPLE), 47);
        assert_eq!(solve_part2(EXAMPLE),54);
    }
}
