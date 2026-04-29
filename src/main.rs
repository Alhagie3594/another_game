use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let t: usize = input.trim().parse().unwrap();
    
    for _ in 0..t {
        input.clear();
        io::stdin().read_line(&mut input).unwrap();
        let n: usize = input.trim().parse().unwrap();
        
        input.clear();
        io::stdin().read_line(&mut input).unwrap();
        let heaps: Vec<u64> = input
            .split_whitespace()
            .map(|x| x.parse().unwrap())
            .collect();
        
        let ones = heaps.iter().filter(|&&x| x == 1).count();
        
        let result = if ones == n {
            // All heaps have 1 coin
            if n % 2 == 0 { "second" } else { "first" }
        } else {
            // At least one heap > 1
            let moves: u64 = heaps.iter().map(|&x| x - 1).sum();
            if moves % 2 == 1 { "first" } else { "second" }
        };
        
        println!("{}", result);
    }
}
