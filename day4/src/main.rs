const INPUT: &str = "02 04 03 01 02 0A 02 07 02 01 03 14 01 05 1E 01 01 28 02 06 02 02 08 02 01 09 05 01 0A 0F 01 0B 32 01 0C 64";

#[derive(Debug, Clone, PartialEq, Eq)]
enum Packet {
    Leaf {
        version: u8,
        reading: u8,
    },
    Group {
        version: u8,
        children: Vec<Packet>,
    },
}

fn parse_hex_bytes(input: &str) -> Result<Vec<u8>, &'static str> {
    input
        .split_whitespace()
        .map(|b| u8::from_str_radix(b, 16).map_err(|_| "invalid hex byte"))
        .collect()
}

/// Parses a single packet from the front of `stream`, advancing the slice past the consumed bytes.

fn parse_packet_two(stream: &mut &[u8]) -> Result<Packet, &'static str> {
    println!("Stream:{:?}",stream); 
    let mut pointer:usize = 0;
    let mut buffer:[u8;3] = [0;3];
    let mut packet: Option<Packet> = None;
    if let  Some(val) = stream.get(pointer..pointer+3){
      pointer +=3;
      buffer = val.try_into().unwrap(); 
      let version = buffer[1];
      println!("version:{}",version);
      match buffer[0]{
        01 => {
          let pkt = Packet::Leaf{version:version,reading:buffer[2]};
          packet = Some(pkt);
          *stream = &stream[pointer..];
        } 
        02 => {
          let child_count = buffer[2];
          let mut child = 0;
          let mut children:Vec<Packet> = Vec::new();
          *stream = &stream[pointer..];
          while child < child_count{
            if let Ok(packet) = parse_packet_two(stream){
              children.push(packet);
            }
            child+=1;
          }
          packet = Some(Packet::Group{version,children});
        

        }
        _ => return Err("Incorrect packet format")
      }

    }   
    match packet{
      Some(val) => Ok(val),
      None => Err("Unable to create packet")
    }
}
fn parse_packet(stream: &mut &[u8]) -> Result<Packet, &'static str> {
    println!("Stream:{:?}",stream); 
    let mut pointer:usize = 0;
    let mut buffer:[u8;3] = [0;3];
    let mut packet: Option<Packet> = None;
    if let  Some(val) = stream.get(pointer..pointer+3){
      pointer +=3;
      buffer = val.try_into().unwrap(); 
      let version = buffer[1];
      println!("version:{}",version);
      match buffer[0]{
        01 => {
          let pkt = Packet::Leaf{version:version,reading:buffer[2]};
          packet = Some(pkt);
          *stream = &stream[pointer..];
        } 
        02 => {
          let child_count = buffer[2];
          let mut child = 0;
          let mut children:Vec<Packet> = Vec::new();
          *stream = &stream[pointer..];
          while child < child_count{
            if let Ok(packet) = parse_packet(stream){
              children.push(packet);
            }
            child+=1;
          }
          packet = Some(Packet::Group{version,children});
        

        }
        _ => return Err("Incorrect packet format")
      }

    }   
    match packet{
      Some(val) => Ok(val),
      None => Err("Unable to create packet")
    }
}

fn parse_all(bytes: &[u8]) -> Result<Vec<Packet>, &'static str> {
    let mut cursor = bytes;
    let mut packets = Vec::new();
    while !cursor.is_empty() {
        packets.push(parse_packet(&mut cursor)?);
        
    }
    Ok(packets)
}
fn total_packets(packets: Vec<Packet>) -> Result<u64,&'static str>{
  let mut total:u64 = 0;
  for packet in packets{
    match packet{
      Packet::Leaf{version,reading} =>{
        total+=version as u64;
      }
      Packet::Group{version,children} =>{
        total+=version as u64; 
        if let Ok(val) = total_packets(children){
          total += val;
        }
      }
    }
  }
  Ok(total)
}

fn total_reading(packets:Vec<Packet>) -> Result<u64,&'static str>{
  let total:u64 = packets.iter().map(|x|x.eval()).collect::<Vec<u64>>().into_iter().sum();
  Ok(total)
}

impl Packet {
    fn eval(&self) -> u64 {
        match self {
            Packet::Leaf { reading, .. } => u64::from(*reading),
            Packet::Group { version, children } => {
                let mut vals = children.iter().map(Packet::eval);
                match version % 4 {
                    0 => vals.sum(),
                    1 => vals.product(),
                    2 => vals.min().unwrap_or(0),
                    3 => vals.max().unwrap_or(0),
                    _ => unreachable!("n % 4 is always in 0..=3"),
                }
            }
        }
    }
}

fn solve_part1(input: &str) -> Result<u64, &'static str> {
    let bytes = parse_hex_bytes(input)?;
    let packets = parse_all(&bytes)?;
    total_packets(packets)
}
fn solve_part2(input:&str) -> Result<u64,&'static str>{
  let bytes = parse_hex_bytes(input)?;
  let packets = parse_all(&bytes)?;
  total_reading(packets)
}
fn main() -> Result<(), &'static str> {
    println!("Part 1: {}", solve_part1(INPUT)?);
    println!("Part 2: {}",solve_part2(INPUT)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "02 03 02 01 05 0A 02 04 01 01 07 14 01 02 1E";

    #[test]
    fn test_example() {
        assert_eq!(solve_part1(EXAMPLE), Ok(21));
    }
}
