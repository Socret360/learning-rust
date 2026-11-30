use std::collections::HashMap;

fn median(vec: &mut [i32]) -> Option<i32> {
    if vec.is_empty() {
        return None;
    }

    vec.sort();

    if vec.len().is_multiple_of(2) {
        let i = vec.len() / 2;
        return Some((vec[i - 1] + vec[i]) / 2);
    }

    Some(vec[vec.len() / 2])
}

fn mode(vec: &[i32]) -> Option<i32> {
    if vec.is_empty() {
        return None;
    }

    let mut counter = HashMap::new();

    for el in vec {
        let count = counter.entry(*el).or_insert(0);
        *count += 1;
    }

    let mut best_k = None;
    let mut best_v = 0;

    for (k, v) in &counter {
        if *v > best_v {
            best_v = *v;
            best_k = Some(*k);
        }
    }

    best_k
}

fn main() {
    let mut values = vec![2, 1, 1, 1, 3];
    println!("median: {:?}", median(&mut values));
    println!("mode: {:?}", mode(&values));
}
