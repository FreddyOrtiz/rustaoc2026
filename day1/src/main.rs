use std::fmt::Debug;

const INPUT: &str = "\
00 0A 04 12 34 56 78 08
00 08 02 FF 00 FF
00 14 03 A1 B2 C3 D0
00 1E 05 01 02 03 04 05 01
00 1F 02 10 10 01
00 28 04 DE AD BE EF 22
00 32 01 42 42
00 32 02 11 22 33
00 40 03 07 08 09 06
00 55 00 00";

#[derive(Debug)]
enum Status{
  Synchronized,
  NotSynchronized
}

#[derive(Debug)]
struct Packet<'a>{
  status:Option<Status>,
  sequence: u16,
  payload: &'a[u8],
  contribution: u64
}

impl<'a> Packet<'a>{
  fn new(seq:u16,payload:&'a[u8]) -> Self {
    Packet{status:None,sequence:seq, payload,contribution:0}
  }
}


fn parse_hex_line(line: &str) -> Result<Vec<u8>, std::num::ParseIntError> {
    line.split_whitespace()
        .map(|byte| u8::from_str_radix(byte, 16))
        .collect()
}

fn solve_part1(input: &str) -> u64 {
  let packets = parse_hex_line(input).unwrap();
  println!("{:?}",packets);
  let mut curr_ptr:usize = 0;
  let mut curr_seq:u16 = 0;
  let mut valid_seq:Vec<Packet> = Vec::new();
  while curr_ptr < packets.len(){
    let seq_bytes = &packets[curr_ptr..curr_ptr+2];
    println!("seq bytes:{:?}",seq_bytes);
    curr_ptr+=2;
    let seq = u16::from_be_bytes(seq_bytes.try_into().unwrap());
    println!("seq:{}",seq);
    let payload_length_bytes = &packets[curr_ptr..curr_ptr+1]; 
    println!("payload length bytes:{:?}",payload_length_bytes);
    curr_ptr+=1;
    let payload_length = u8::from_be_bytes(payload_length_bytes.try_into().unwrap());
    println!("payload length:{}",payload_length);
    let payload = &packets[curr_ptr..curr_ptr+payload_length as usize];
    println!("payload:{:?}",payload);
    curr_ptr+=payload_length as usize;
    let checksum = &packets[curr_ptr..curr_ptr+1];
    println!("checksum:{:?}",checksum);
    curr_ptr+=1;
    let calculation = payload.iter().fold(0,|acc,&b| acc ^ b);
    println!("calculation:{}",calculation);
    if seq > curr_seq && calculation == u8::from_be_bytes(checksum.try_into().unwrap()){
      curr_seq = seq;
      let packet = Packet::new(seq,&payload);
      valid_seq.push(packet);
    }
    println!("{:?}",valid_seq);
    let solution_two = valid_synch_packets(&mut valid_seq); 

    println!("Solution two:{}",solution_two);
  }
  
  let total:Vec<u64> = valid_seq.iter().map(|x|x.sequence as u64).collect();
  total.iter().sum()
}

fn valid_synch_packets(packets:&mut Vec<Packet>)-> u64{
  let mut prev_seq:u16 = 0;
  let mut total: u64 = 0;
  for (indx,packet) in packets.iter_mut().enumerate(){
    if indx == 0{
      packet.contribution = packet.payload.iter().enumerate().map(|(x,y)| ((x+1)*(*y as usize))as u64).collect::<Vec<u64>>().into_iter().sum();
      packet.contribution *= packet.sequence as u64;
      packet.status = Some(Status::Synchronized);
      prev_seq = packet.sequence;
      total+=packet.contribution; 
    }else{
      if packet.sequence - prev_seq <= 15{
        
        packet.contribution = packet.payload.iter().enumerate().map(|(x,y)| ((x+1)*(*y as usize))as u64).collect::<Vec<u64>>().into_iter().sum();
        packet.contribution *= packet.sequence as u64;
        packet.status = Some(Status::Synchronized);
        prev_seq = packet.sequence;
        total+=packet.contribution;
      }
    }
  }
  total
}

fn main() {
    println!("Part 1: {}", solve_part1(INPUT));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
00 01 03 10 20 30 00
00 02 02 AA BB 11
00 01 01 FF FF
00 05 04 01 02 03 04 04";

    #[test]
    fn test_example() {
        assert_eq!(solve_part1(EXAMPLE), 8);
    }
}
