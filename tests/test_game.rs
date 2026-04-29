#[test]
fn test_cses_example() {
    // Test case 1: 1 2 3 -> first wins
    let heaps = vec![1, 2, 3];
    let ones = heaps.iter().filter(|&&x| x == 1).count();
    let n = heaps.len();
    
    let result = if ones == n {
        if n % 2 == 0 { "second" } else { "first" }
    } else {
        let moves: u64 = heaps.iter().map(|&x| x - 1).sum();
        if moves % 2 == 1 { "first" } else { "second" }
    };
    
    assert_eq!(result, "first");
}

#[test]
fn test_all_ones_odd() {
    let heaps = vec![1, 1, 1];
    let ones = heaps.iter().filter(|&&x| x == 1).count();
    let n = heaps.len();
    
    let result = if ones == n {
        if n % 2 == 0 { "second" } else { "first" }
    } else {
        let moves: u64 = heaps.iter().map(|&x| x - 1).sum();
        if moves % 2 == 1 { "first" } else { "second" }
    };
    
    assert_eq!(result, "first");
}

#[test]
fn test_all_ones_even() {
    let heaps = vec![1, 1];
    let ones = heaps.iter().filter(|&&x| x == 1).count();
    let n = heaps.len();
    
    let result = if ones == n {
        if n % 2 == 0 { "second" } else { "first" }
    } else {
        let moves: u64 = heaps.iter().map(|&x| x - 1).sum();
        if moves % 2 == 1 { "first" } else { "second" }
    };
    
    assert_eq!(result, "second");
}
