use std::{cmp::Reverse, collections::{BinaryHeap, HashMap }};

const INPUT: &str = "\
0142
1283
23C3
0422
4563
53A2
3653
6722
27F1
1592
46B0
7843
8972
69E2
3313";

const INPUT_PART2: &str = "\
1237
2546
5967
1357
3646
6976
1423
4992
39E7";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Link {
    src: u16,
    dst: u16,
    latency: u16,
    active: u16,
    encrypted: u16,
    parity: u16
}

impl Link {
    fn from_word(word: u16) -> Option<Self> {
      let src:u16 = shift(word,12) & 15;
      let dst:u16 = shift(word,8) & 15;
      let latency:u16 = shift(word,3) & 31;
      let encrypted = shift(word,2) & 1;
      let active = shift(word,1) & 1;
      let parity = word & 1; 
      let link = Link{src,dst,latency,active,encrypted,parity};
      Some(link) 
    }
}

fn parse_links(input: &str) -> Result<Vec<Link>, &'static str> {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|hex| u16::from_str_radix(hex, 16).map_err(|_| "invalid hex word"))
        .map(|res| res.map(Link::from_word))
        .filter_map(Result::transpose)
        .collect()
}

fn solve_part1(input: &str) -> Result<u64, &'static str> {
    let links = parse_links(input)?;
    let mut src = 0;
    let mut dst = 0;
    let mut latency = 0;
    let mut total = 0;
    for link in links{
    
        src = link.src;
        dst = link.dst;
        latency = link.latency;
      let ones = count_ones(src) + count_ones(dst) + count_ones(latency) + count_ones(link.active) + count_ones(link.encrypted);
      let valid_parity = ones % 2;
      if link.parity == valid_parity && link.active == 1 && src != dst{
        let sum =(src + dst)*latency; 
        total += sum;  
      }
    }
    let sum:u64 = total as u64;
    Ok(sum)
}
#[derive(Debug)]
struct Node {
  dst: u16,
  latency: u16
}

fn solve_part2(input:&str) -> Result<u64,&'static str>{
  let links = parse_links(input)?;
  let encrypt_links: Vec<Link> = links.into_iter().filter(|x|x.encrypted == 1).collect();
  let graph: HashMap<u16,Vec<Node>> = fill_graph(encrypt_links);
  let (path,cost): (Vec<u16>,u16) = shortest_path(graph,1,9);
  Ok((path.len() as u16 * cost) as u64)
}

fn shortest_path(graph:HashMap<u16,Vec<Node>>,source:u16,destination:u16) ->(Vec<u16>,u16){
  let mut distance: HashMap<u16,u16> = graph.iter().flat_map(|(&src,neighbors)|{std::iter::once(src).chain(neighbors.iter().map(|node|node.dst))}).map(|id|(id,u16::MAX)).collect();
  let mut previous: HashMap<u16,u16> = HashMap::new();
  distance.insert(source,0u16);

  let mut queue = BinaryHeap::new();
  queue.push(Reverse((0_u16,source))); 
  while let Some(Reverse((cost,node))) = queue.pop(){

    if cost > *distance.get(&node).unwrap_or(&u16::MAX){
      continue;
    }

    if node == destination{
      break;
    }
    if let Some(neighbors) = graph.get(&node){
      for neighbor in neighbors{
        let Some(new_cost) = cost.checked_add(neighbor.latency) else{
          continue;
        };
        if new_cost < *distance.get(&neighbor.dst).unwrap_or(&u16::MAX){
          distance.insert(neighbor.dst,new_cost);
          previous.insert(neighbor.dst,node); 
          queue.push(Reverse((new_cost,neighbor.dst)));
        }
      }
    }
  }
  let total_cost = *distance.get(&destination).unwrap();
  if total_cost == u16::MAX{
    let v:Vec<u16> = Vec::new();
    return (v,0);
  }
  let mut path:Vec<u16> = Vec::new();
  let mut node = destination;
  while node != source{ 
    node = *previous.get(&node).unwrap();
    path.push(node);
  }
  path.reverse();
  (path,distance[&destination])
}

fn fill_graph(links:Vec<Link>) -> HashMap<u16,Vec<Node>>{
  let mut graph:HashMap<u16,Vec<Node>> = HashMap::new();
  for link in links{
    let node = Node {dst:link.dst,latency:link.latency};
    graph.entry(link.src).or_default().push(node);
  }
  graph
}

fn count_ones(num:u16) -> u16{
  let num_str:String = format!("{num:b}");
  num_str.chars().filter(|&x| x == '1').count() as u16
}

fn main() -> Result<(), &'static str> {
    println!("Part 1: {}", solve_part1(INPUT)?);
    println!("Part 1 with new input: {}",solve_part1(INPUT_PART2)?);
    println!("Part 2: {}",solve_part2(INPUT_PART2)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
1253
34A2
1123
5630";

    #[test]
    fn test_example() {
        assert_eq!(solve_part1(EXAMPLE), Ok(170));
    }
}

fn shift(value:u16,amount:usize) -> u16{
  value >> amount 
}
